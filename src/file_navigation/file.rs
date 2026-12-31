mod export;

use crate::utils;
use regex::{Captures, Regex};
use serde::Deserialize;
use std::error::Error;
use std::path::Path;
use std::sync::LazyLock;
use std::{fs, io};
use tracing::{debug, info, trace};

#[derive(Debug)]
pub struct File {
    pub(crate) name: String,
    // default: String,
    // named: String,
    // import_alias: String,
    // typed: String,
    // members: String,
}

impl File {
    pub fn new<T>(path: T) -> Result<Self, Box<dyn Error>>
    where
        T: AsRef<Path>,
    {
        let lines = fs::read_to_string(path.as_ref())?;
        trace!(
            file_name = utils::file_name(&path)?.to_string(),
            "{}", lines
        );
        let exports = parse_exports(&lines)?;
        debug!(export=?exports);
        Ok(File {
            name: utils::file_name(&path)?.to_string(),
        })
    }
}

