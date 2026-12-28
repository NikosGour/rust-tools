use crate::utils::init_logging;
use std::error::Error;
use std::fs;
use std::fs::DirEntry;
use std::path::Path;
use tracing::{debug, info};

pub mod utils;

const EXCLUDED_DIRECTORIES: &[&str] = &["node_modules"];
const ALLOWED_EXTENSIONS: &[&str] = &["tsx", "ts", "jsx", "js"];

fn main() -> Result<(), Box<dyn Error>> {
    init_logging();
    parse_tree(r#"C:\Users\ngournakis\Documents\Projects\cosmote-id"#)?;
    Ok(())
}

fn parse_tree<P>(dir: P) -> Result<(), Box<dyn Error>>
where
    P: AsRef<Path>,
{
    for entry in fs::read_dir(&dir)? {
        let entry = entry?;
        let path = entry.path();

        debug!(parent =? dir.as_ref(), path =? path, type_ =? entry.file_type()?, "read child");
        if should_skip_file(&entry)? {
            debug!(dir =? path.file_name().unwrap(), full_path =? path, "Skipped excluded directory");
            continue;
        }
        if entry.file_type()?.is_dir() {
            parse_tree(path)?;
        }
    }
    Ok(())
}

fn should_skip_file(node: &DirEntry) -> Result<bool, Box<dyn Error>> {
    let path = node.path();
    match path.file_name() {
        None => {
            return Err(format!("Couldn't read file_name for path: {:?}", path).into());
        }
        Some(file_name) => {
            if EXCLUDED_DIRECTORIES.contains(&file_name.to_str().unwrap()) {
                return Ok(true);
            }
        }
    }
    let is_file = node.file_type()?.is_file();
    let extension = path.extension().unwrap().to_str().unwrap();
    Ok(is_file && !ALLOWED_EXTENSIONS.contains(&extension))
}
