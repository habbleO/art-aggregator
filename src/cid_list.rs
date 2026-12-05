use serde::{Deserialize, Serialize};
use serde_json::to_string_pretty;

use std::fs::OpenOptions;
use std::io;

#[derive(Serialize, Deserialize, Debug)]
pub struct CidList {
    data: Vec<String> 
}

impl CidList {
    pub const CIDS_FILE: &str = "cids.json";

    /// Returns a new CidList using data from Self::CIDS_FILE.
    pub fn build() -> Self {
        // If this is the first time a CidList has been built, create the file.
        let _  = ensure_file_exists(Self::CIDS_FILE);

        // Try to read the file. Todo: fail gracefully if the read fails instead of defaulting to
        // an empty string.
        let file_text = std::fs::read_to_string(Self::CIDS_FILE)
            .unwrap_or(String::from(""));

        // Try to parse into a CidList
        let result: Result<CidList, _> = serde_json::from_str(&file_text);

        // If successful, return the CidList. If not successful, overwrite the file and and create 
        // a new CidList.
        match result {
            Ok(res) => return res,
            Err(_) => {
                let new = CidList {data: Vec::new()};
                let serialized = to_string_pretty(&new).unwrap();
                let _ = std::fs::write(Self::CIDS_FILE, serialized);
                return new;
            }
        }
    }

    /// Whenever something is added to the CidList, sync the file with the instance.
    pub fn update_file(&self) -> Result<(), anyhow::Error> {
        let serialized = to_string_pretty(&self)?;
        std::fs::write(Self::CIDS_FILE, serialized)?;

        Ok(())
    }

    /// Adds a new element to the CidList. May error if syncing it to Self::CIDS_FILE fails.
    pub fn add(&mut self, new: String) -> Result<(), anyhow::Error> {
        self.data.push(new);

        self.update_file()

    }

    /// Checks if the CidList contains a given CID.
    pub fn contains(&self, query: &str) -> bool {
        self.data.contains(&query.to_owned())
    }
}

/// Creates a new file if it does not already exist.
/// Todo: Double check this function.
fn ensure_file_exists(path: &str) -> io::Result<()> {
    OpenOptions::new()
        .write(true)
        .create(true)
        .open(path)?;
    Ok(())
}