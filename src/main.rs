use tracing::info;
use crate::utils::init_logging;

pub mod utils;

fn main() {
    init_logging();
    info!(test = "nikos","Hello, world!");
}
