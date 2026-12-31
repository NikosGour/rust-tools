use crate::file_navigation::{parse_tree, Node};
use crate::utils::init_logging;
use std::error::Error;
use tracing::debug;

mod file_navigation;
pub mod utils;

fn main() -> Result<(), Box<dyn Error>> {
    init_logging();
    // let x = parse_tree(r#"C:\Users\ngournakis\Documents\Projects\cosmote-id"#)?;
    let x = parse_tree(r#"C:\Users\ngournakis\Documents\Projects\cosmote-id\src\styles"#)?;
    x.children.iter().for_each(|node| {
        match node {
            Node::Dir(ndir) => {
                debug!("child-dir: {}", ndir.name);
                ndir.print_children()
            }
            Node::File(nfile) => {debug!("child: {}", nfile.name)}
        }
    });

    Ok(())
}
