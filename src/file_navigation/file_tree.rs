use tracing::debug;
use crate::file_navigation::{BarrelFile, Node};

#[derive(Debug)]
pub struct FileTree {
    pub(crate) name: String,
    pub(crate) barrel_file: BarrelFile,
    pub(crate) children: Vec<Node>,
    is_root: bool,
}

impl FileTree {
    pub fn new_root(name: String, children: Vec<Node>) -> Self {
        let is_root = true;
        let barrel_file = BarrelFile::resolve_barrel_file(&children, is_root);
        FileTree {
            name,
            barrel_file,
            children,
            is_root,
        }
    }
    pub fn new(name: String, children: Vec<Node>) -> Self {
        let is_root = false;
        let barrel_file = BarrelFile::resolve_barrel_file(&children, is_root);
        FileTree {
            name,
            barrel_file,
            children,
            is_root,
        }
    }

    pub fn print_children(&self) {
        debug!("parent: {}", self.name);
        for child in &self.children {
            debug!("{:?}", child.name());
        }
    }
}
