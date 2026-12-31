use std::error::Error;
use std::str::FromStr;
use std::sync::LazyLock;
use regex::{Captures, Regex};
use tracing::debug;

#[derive(Debug, PartialEq, Eq, Default)]
struct Export {
    is_default: bool,
    is_type: bool,
    export_type: ExportType,
}
#[derive(Debug, PartialEq, Eq, Default)]
enum ExportType {
    Named(String),
    List(Vec<String>),
    #[default]
    Wildcard,
}

const RE_CAPTURE_EXPORTS: &str = r#"(?x)
\bexport\s+
(?:
    (?:
        (?:(?P<default>default)\s+)?
        (?:declare\s+)?
        (?:abstract\s+)?
        (?:async\s+)?
        (?P<kind>
            const\s+enum
            | const
            | let
            | var
            | function(?:\s*\*)?
            | class
            | interface
            | type
            | enum
            | namespace
            | module
        )\s+

        | (?P<default_reference>default)\s+
        | (?P<umd_namespace>as\s+namespace)\s+
        | (?P<import_alias>import)\s+
        | (?P<type_namespace>type\s+)?
          \*\s*(?P<namespace>as)\s+
        | (?P<assignment>=)\s*
    )
    (?P<name>[\w$]+)

    | (?P<type_list>type\s*)?
      \{(?P<members>[^}]*)\}
      (?:\s*from\s*["'](?P<module_path>[^"']+)["'])?

    | (?P<type_only>type\s+)?
      \*\s*from\s*["'](?P<wildcard_path>[^"']+)["']
)"#;

static RE_EXPORTS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(RE_CAPTURE_EXPORTS).expect("regex exports should compile"));

impl Export {
    fn is_type(captures: &Captures) -> bool {
        let Some(match_) = captures.name("kind") else {
            return false;
        };
        let match_ = match_.as_str();

        match_ == "interface" || match_ == "type"
    }

    fn is_default(captures: &Captures) -> bool {
        captures.name("default").is_some() || captures.name("default_reference").is_some()
    }
}

fn parse_exports(lines: &str) -> Result<Vec<Export>, Box<dyn Error>> {
    let mut exports = vec![];
    for matches in RE_EXPORTS.find_iter(lines) {
        debug!(captures =? RE_EXPORTS.captures(lines), "match: {}", matches.as_str());
    }
    for captures in RE_EXPORTS.captures_iter(lines) {
        let Some(export) = parse_export_type(&captures) else {
            continue;
        };

        let export = Export {
            export_type: export,
            is_default: Export::is_default(&captures),
            is_type: Export::is_type(&captures),
        };

        exports.push(export)
    }

    Ok(exports)
}

fn parse_export_type(captures: &regex::Captures) -> Option<ExportType> {
    if let Some(members) = captures.name("members") {
        debug!("Export list: {}", members.as_str());
        Some(ExportType::List(
            members
                .as_str()
                .split(",")
                .filter_map(|s| match s.trim() {
                    "" => None,
                    s => Some(s.to_string()),
                })
                .collect(),
        ))
    } else if let Some(name) = captures.name("name") {
        debug!("Named export: {}", name.as_str());
        Some(ExportType::Named(name.as_str().to_string()))
    } else if let Some(path) = captures.name("wildcard_path") {
        debug!("Wildcard re-export: {}", path.as_str());
        Some(ExportType::Wildcard)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Export, ExportType, RE_EXPORTS, parse_export_type, parse_exports,
    };
    use assert_unordered::assert_eq_unordered;
    use pretty_assertions::assert_eq;
    use std::assert_matches;
    #[test]
    fn test_parse_export_type_basic_inline() {
        let ts = r#"export const BasicLayout = styled("div")<StyleProps>( "#;
        let captures = RE_EXPORTS
            .captures(ts)
            .expect("regex should compile and capture");
        let exports = parse_export_type(&captures).expect("export type should exist");

        assert_eq!(exports, ExportType::Named(r#"BasicLayout"#.to_string()));
    }

    #[test]
    fn test_parse_export_type_basic_list() {
        let ts = r#"export {
                          BasicLayout,
                          BoxRow,
                          BoxTitle,
                          DoubleRowWrapper,
                          IndividualBox,
                          LastRenewal,
                          LeftColWrapper,
                          ExclamationOctagonStyled,
                          SvgWrapper,
                          textInputOverrides,
                          Title,
                          UserRow,
                        } from "./styles";
                        "#;
        let captures = RE_EXPORTS
            .captures(ts)
            .expect("regex should compile and capture");
        let exports = parse_export_type(&captures).expect("export type should exist");

        let exports = match exports {
            ExportType::List(exports) => exports,
            _ => panic!("exports type should match"),
        };

        assert_eq_unordered!(
            exports,
            [
                "BasicLayout",
                "BoxRow",
                "BoxTitle",
                "DoubleRowWrapper",
                "IndividualBox",
                "LastRenewal",
                "LeftColWrapper",
                "ExclamationOctagonStyled",
                "SvgWrapper",
                "textInputOverrides",
                "Title",
                "UserRow"
            ]
            .iter()
            .map(|s| s.to_string())
            .collect::<Vec<_>>()
        );
    }

    #[test]
    fn test_parse_lines_default_inline() {
        let ts = r#"export default ConnectionSearch"#;
        let exports = parse_exports(ts).expect("should parse exports");
        assert_eq!(exports.len(), 1);

        assert_eq!(
            *exports.first().expect("should have export"),
            Export {
                export_type: ExportType::Named("ConnectionSearch".into()),
                is_default: true,
                ..Export::default()
            }
        );
    }

    #[test]
    fn text_parse_lines_interface_inline() {
        let ts = r#"export interface Suggestion {
                      description: string;
                      place_id: string;
                      }"#;

        let exports = parse_exports(ts).expect("should parse exports");
        assert_eq!(exports.len(), 1);

        assert_eq!(
            *exports.first().expect("should have export"),
            Export {
                export_type: ExportType::Named("Suggestion".into()),
                is_type: true,
                ..Export::default()
            }
        );
    }

    #[test]
    fn text_parse_lines_type_inline() {
        let ts = r#"export type IAddressFields = z.infer<typeof AddressFieldsSchema>;"#;

        let exports = parse_exports(ts).expect("should parse exports");
        assert_eq!(exports.len(), 1);

        assert_eq!(
            *exports.first().expect("should have export"),
            Export {
                export_type: ExportType::Named("IAddressFields".into()),
                is_type: true,
                ..Export::default()
            }
        );
    }

}
