use crate::file_navigation::{File, FileTree};

#[derive(Debug)]
pub enum Node
{
    Dir(FileTree),
    File(File),
}

impl Node {
    pub fn name(&self) -> &str {
        match self {
            Node::Dir(dir) => &dir.name,
            Node::File(file) => &file.name,
        }
    }
}

pub fn is_leaf(children: &[Node]) -> bool {
    if children.is_empty() {
        return true;
    }

    if children.iter().any(|node| matches!(node, Node::Dir(..))) {
        return false;
    }

    true
}
