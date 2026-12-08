use serde::{Deserialize, Serialize};
use serde_json::{from_str, to_string_pretty};
use std::io;
use std::path::{Path, PathBuf};

/// A list of all post CIDS currently stored on disk (excluding delted files). Synced with a
/// file containing those CIDS.
#[derive(Debug)]
pub struct CidList {
    data: Vec<String>,
    path: PathBuf,
}

/// Helper (private) struct to represent how the CidList is stored on disk. This is done so that
/// CidList may change its implementation (such as to a HashSet) without that affecting how it is
/// stored.
#[derive(Serialize, Deserialize, Debug)]
struct CidFile {
    data: Vec<String>,
}

impl CidList {
    /// The default path for a CidList to be stored.
    pub const DEFAULT_PATH: &str = "cids.json";

    /// Returns Ok(CidList) containing a new CidList with the data from `file`. If `file` is not
    /// found, returns a new, empty list. If `file` is corrupt or there are other errors from
    /// trying to open it, that error is propagated. Does not overwrite `file`, that only happens
    /// in add().
    pub fn build(file: &Path) -> Result<Self, anyhow::Error> {
        // Try reading `file` to a string.
        let cids: CidFile = match std::fs::read_to_string(file) {
            // Ok: If it's empty, create a new CidFile. Otherwise, try to parse the data. If that
            // parsing fails (such as in a corrupt file), propagate the error.
            Ok(data) => {
                if data.trim().is_empty() {
                    CidFile { data: Vec::new() }
                } else {
                    from_str(&data)?
                }
            }
            // If the file is not found create a new CidFile.
            Err(e) if e.kind() == io::ErrorKind::NotFound => CidFile { data: Vec::new() },
            // If there is another error (such as permission errors), propagate it.
            Err(e) => return Err(e.into()),
        };

        // Return if everything is okay.
        Ok(CidList {
            data: cids.data,
            path: file.to_path_buf(),
        })
    }

    /// The same as build() but the CidList is build from CidList::DEFAULT_PATH.
    pub fn build_default() -> Result<Self, anyhow::Error> {
        Self::build(Path::new(Self::DEFAULT_PATH))
    }

    /// Whenever something is added to the CidList, sync the file with the instance. Uses the
    /// helper CidFile struct to do this.
    fn update_file(&self) -> Result<(), anyhow::Error> {
        // CidFile struct to represent the .json format.
        let cid_file = CidFile {
            data: self.data.clone(),
        };

        // Write the data to self.path, and propagate errors.
        let text = to_string_pretty(&cid_file)?;

        std::fs::write(&self.path, text)?;

        Ok(())
    }

    /// Adds a new element to the CidList. May fail if the file associated with this CidList
    /// cannot be read/written to. Returns `true` if the CID was added, and `false` if it was
    /// already contained in the CidList. If it was already contained, then the file is not
    /// accessed. Rewrites the file associated with this CidList.
    pub fn add(&mut self, new: String) -> Result<bool, anyhow::Error> {
        // Guard, if self already contains the new CID, don't do anything and return `false`.
        if self.contains(&new) {
            return Ok(false);
        }

        // Add `new` to the CidList.
        self.data.push(new);

        // If updating the file errors, remove the new CID from the list (to keep them synced) and
        // propagate the error.
        match self.update_file() {
            Ok(_) => Ok(true),
            Err(e) => {
                self.data.pop();
                Err(e)
            }
        }
    }

    /// Checks if the CidList contains a given CID.
    pub fn contains(&self, query: &str) -> bool {
        self.data.iter().any(|x| query == x)
    }

    #[cfg(test)]
    pub fn data(&self) -> Vec<&str> {
        self.data.iter().map(String::as_str).collect()
    }
}
