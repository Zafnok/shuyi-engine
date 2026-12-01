//! The player's progress, kept in their storage: the furthest level
//! reached, with the version of its format.

// ANCHOR: uses
use serde::{Deserialize, Serialize};
use shuyi::core::{SaveFormat, SaveHeader};
use shuyi::ui::storage::{Storage, StorageError};
// ANCHOR_END: uses

// ANCHOR: progress
/// What is kept: the version of the format, and the furthest level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Progress {
    /// The version of the format that wrote it.
    pub version: u32,
    /// The furthest level reached, counted from 0.
    pub furthest: usize,
}

impl SaveFormat for Progress {
    const NAME: &'static str = "Progress";
    /// Raised whenever this type changes shape or meaning.
    const VERSION: u32 = 1;
}

/// Where it is kept, in the player's profile.
// check-text: not player text, a storage key
pub const KEY: &str = "progress";

/// The furthest level kept, or `None` if nothing readable is kept: no
/// save, another version's, or a damaged one. An error if the storage
/// couldn't be read: then what is kept is unknown.
pub fn saved(storage: &dyn Storage) -> Result<Option<usize>, StorageError> {
    let Some(text) = storage.read(KEY)? else {
        return Ok(None);
    };
    match ron::from_str::<SaveHeader<Progress>>(&text) {
        Ok(header) if header.is_current() => {
            let progress = ron::from_str::<Progress>(&text).ok();
            Ok(progress.map(|progress| progress.furthest))
        }
        _ => Ok(None),
    }
}

/// The furthest level reached, to show: the first, if nothing readable is
/// kept or the storage couldn't be read.
pub fn furthest(storage: &dyn Storage) -> usize {
    saved(storage).ok().flatten().unwrap_or(0)
}

/// Keeps `level` as the furthest reached, if it is further than what is
/// kept. A failed read writes nothing and returns its error: the save it
/// couldn't read may hold a further level.
pub fn reached(storage: &mut dyn Storage, level: usize) -> Result<(), StorageError> {
    if level <= saved(storage)?.unwrap_or(0) {
        return Ok(());
    }
    let progress = Progress {
        version: Progress::VERSION,
        furthest: level,
    };
    let text = ron::to_string(&progress).map_err(|e| StorageError::Backend(e.to_string()))?;
    storage.write(KEY, &text)
}
// ANCHOR_END: progress

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use shuyi::ui::storage::MemoryStorage;

    use super::*;

    /// A storage whose next read fails, as a busy file or a browser's
    /// storage refusing once does.
    #[derive(Debug, Default)]
    struct FailsOnce {
        kept: MemoryStorage,
        failed: Cell<bool>,
    }

    impl Storage for FailsOnce {
        fn read(&self, key: &str) -> Result<Option<String>, StorageError> {
            if self.failed.replace(true) {
                self.kept.read(key)
            } else {
                Err(StorageError::Backend("busy".to_owned()))
            }
        }
        fn write(&mut self, key: &str, value: &str) -> Result<(), StorageError> {
            self.kept.write(key, value)
        }
        fn delete(&mut self, key: &str) -> Result<(), StorageError> {
            self.kept.delete(key)
        }
        fn list(&self) -> Result<Vec<String>, StorageError> {
            self.kept.list()
        }
    }

    #[test]
    fn a_save_that_couldnt_be_read_isnt_written_over() {
        let mut storage = FailsOnce::default();
        reached(&mut storage.kept, 4).unwrap();
        assert!(reached(&mut storage, 1).is_err());
        assert_eq!(saved(&storage), Ok(Some(4)));
        assert_eq!(furthest(&storage), 4);
    }
}
