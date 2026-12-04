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

    pub fn build() -> Self {

        let _  = ensure_file_exists(Self::CIDS_FILE);

        let file_text = std::fs::read_to_string(Self::CIDS_FILE)
            .unwrap_or(String::from(""));

        let result: Result<CidList, _> = serde_json::from_str(&file_text);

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

    pub fn update_file(&self) -> Result<(), anyhow::Error> {
        let serialized = to_string_pretty(&self)?;
        std::fs::write(Self::CIDS_FILE, serialized)?;

        Ok(())
    }

    pub fn add(&mut self, new: String) -> Result<(), anyhow::Error> {
        self.data.push(new);

        self.update_file()

    }

    pub fn contains(&self, query: &str) -> bool {
        self.data.contains(&query.to_owned())
    }
}

/// Double check this function.
fn ensure_file_exists(path: &str) -> io::Result<()> {
    OpenOptions::new()
        .write(true)
        .create(true)
        .open(path)?;
    Ok(())
}