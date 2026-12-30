use crate::file_navigation::{is_leaf, Node};

#[derive(Debug)]
pub enum BarrelFile {
    NeedNot,
    Has,
    HaveNot,
}

impl BarrelFile {
    pub fn resolve_barrel_file(children: &[Node], is_root: bool) -> BarrelFile {
        if is_root {
            return BarrelFile::NeedNot;
        }

        if children.is_empty() {
            return BarrelFile::NeedNot;
        }

        if children.iter().any(|node| node.name().trim() == "index.ts") {
            return BarrelFile::Has;
        }

        if children
            .iter()
            .filter_map(|node| match node {
                Node::Dir(dir) => Some(dir),
                Node::File(_) => None,
            })
            .all(|dir| matches!(dir.barrel_file, BarrelFile::NeedNot))
        {
            return BarrelFile::NeedNot;
        }

        if is_leaf(children) {
            return BarrelFile::HaveNot;
        }

        BarrelFile::HaveNot
    }
}
