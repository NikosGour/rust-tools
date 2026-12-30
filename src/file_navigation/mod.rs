use crate::utils::file_name;
use std::error::Error;
use std::fs;
use std::fs::DirEntry;
use std::path::Path;
use tracing::{debug, error, trace};

mod node;
pub use node::*;
mod file;
pub use file::*;
mod file_tree;
pub use file_tree::*;
mod barrel_file;
pub use barrel_file::*;
const EXCLUDED_DIRECTORIES: &[&str] = &["node_modules", ".git", ".idea", ".vscode", "dist", "public"];
const ALLOWED_EXTENSIONS: &[&str] = &["tsx", "ts", "jsx", "js"];

pub fn parse_tree<P>(dir: P) -> Result<FileTree, Box<dyn Error>>
where
    P: AsRef<Path>,
{
    match parse_tree_non_root(dir, true) {
        Ok(Node::Dir(file_tree)) => Ok(file_tree),
        Ok(Node::File(_)) => Err("found file as root element".into()),
        Err(err) => Err(err),
    }
}
fn parse_tree_non_root<P>(dir: P, is_root: bool) -> Result<Node, Box<dyn Error>>
where
    P: AsRef<Path>,
{
    let mut children = vec![];
    for entry in fs::read_dir(&dir)? {
        let entry = entry?;
        let path = entry.path();

        if let Ok((skip, reason)) = should_skip_node(&entry)
            && skip
        {
            if let Some(reason) = reason {
                debug!(node =% path.file_name().unwrap().display(), full_path =% path.display(), "skipped, reason: {reason}");
            } else {
                error!(node =% path.file_name().unwrap().display(), full_path =% path.display(), "skipped, found no reason for skipping")
            };
            continue;
        }

        debug!(path =% path.display(), parent =% dir.as_ref().display(), "read child");

        let child: Node = if entry.file_type()?.is_dir() {
            parse_tree_non_root(path, false)?
        } else {
            Node::File(File {
                name: file_name(&path)?.to_string(),
            })
        };
        children.push(child);
    }

    Ok(Node::Dir(if is_root {
        FileTree::new(file_name(&dir)?.to_string(), children)
    } else {
        FileTree::new_root(file_name(&dir)?.to_string(), children)
    }))
}

fn should_skip_node(node: &DirEntry) -> Result<(bool, Option<&str>), Box<dyn Error>> {
    let path = node.path();
    match path.file_name() {
        None => {
            return Err(format!("couldn't read file_name for path: {:?}", path).into());
        }
        Some(file_name) => {
            if EXCLUDED_DIRECTORIES.contains(&file_name.to_str().unwrap()) {
                return Ok((true, Some("excluded directory")));
            }
        }
    }
    let file_type = node.file_type()?;
    if file_type.is_dir() {
        return Ok((false, None));
    }

    trace!(path = %path.display(), ftype =? node.file_type()?, is_file = file_type.is_file(), "file type: ");
    let extension = path.extension();
    if file_type.is_file() && extension.is_none() {
        return Ok((true, Some("no extension")));
    };

    let Some(extension) = extension else {
        return Err(format!(
            "file is neither file nor dir and has no extension: {:?}, {:?}",
            path, file_type
        )
        .into());
    };

    let extension = extension.to_str().unwrap();
    if file_type.is_file() && !ALLOWED_EXTENSIONS.contains(&extension) {
        return Ok((true, Some("not allowed extension")));
    }

    Ok((false, None))
}
