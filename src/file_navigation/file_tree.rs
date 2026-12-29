use std::marker::PhantomData;
use crate::file_navigation::{BarrelFile, Node};

trait FileTreeType {}
pub struct Root;
pub struct NonRoot;

impl FileTreeType for Root {}
impl FileTreeType for NonRoot {}

pub struct FileTree<IsRoot = NonRoot>
where
    IsRoot: FileTreeType,
{
    pub(crate) name: String,
    pub(crate) barrel_file: BarrelFile,
    children: Vec<Node>,
    file_tree_type: PhantomData<IsRoot>,
}

impl<IsRoot> FileTree<IsRoot>
where
    IsRoot: FileTreeType,
{
    pub fn new(name: String, children: Vec<Node>) -> FileTree<NonRoot> {
        let barrel_file = BarrelFile::resolve_barrel_file(&children, false);
        FileTree {
            name,
            barrel_file,
            children,
            file_tree_type: Default::default(),
        }
    }
    pub fn new_root(name: String, children: Vec<Node>) -> FileTree<Root> {
        let barrel_file = BarrelFile::resolve_barrel_file(&children, true);
        FileTree {
            name,
            barrel_file,
            children,
            file_tree_type: Default::default(),
        }
    }
}
