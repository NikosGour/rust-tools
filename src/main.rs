use crate::utils::init_logging;
use std::error::Error;
use crate::file_navigation::parse_tree;

mod file_navigation;
pub mod utils;


fn main() -> Result<(), Box<dyn Error>> {
    init_logging();
    let x = parse_tree(r#"C:\Users\ngournakis\Documents\Projects\cosmote-id"#)?;
    x.print_children();
    Ok(())
}

