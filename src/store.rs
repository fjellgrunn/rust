use crate::{Error, Item, Key, Result, check, dumps, model::kind};
use std::{
    collections::HashMap,
    io::{ErrorKind, Write},
    path::Path,
};

/// Readers may perform I/O. The mutable borrow also supports transaction-scoped clients.
pub trait Reader {
    fn get(&mut self, key: &Key) -> Result<Option<Item>>;
}

impl<R: Reader + ?Sized> Reader for &mut R {
    fn get(&mut self, key: &Key) -> Result<Option<Item>> {
        (**self).get(key)
    }
}

pub trait Collection: Store {
    /// List direct children in token order. Pass None to list primary items only.
    fn children(
        &mut self,
        kt: &str,
        parent: Option<&Key>,
        limit: usize,
        offset: usize,
    ) -> Result<Vec<Item>>;
}

pub trait Store: Reader {
    fn create(&mut self, item: &Item) -> Result<()>;
    /// Conditional full replacement. Key changes are never updates.
    fn replace(&mut self, expected: &Item, replacement: &Item) -> Result<()>;
    /// Conditional hard delete. There is no cascade.
    fn remove(&mut self, expected: &Item) -> Result<()>;
}

pub(crate) fn page(kt: &str, limit: usize, offset: usize) -> Result<()> {
    kind(kt)?;
    check(
        (1..=1000).contains(&limit) && offset <= 1_000_000,
        "invalid page",
    )
}

pub(crate) fn same(old: &Item, new: &Item) -> Result<()> {
    check(old.key() == new.key(), "replacement cannot move an item")
}

#[derive(Default)]
pub struct MemoryStore(HashMap<Key, Item>);
impl MemoryStore {
    pub fn from_items(items: &[Item]) -> Result<Self> {
        let mut store = Self::default();
        for item in items {
            store.create(item)?;
        }
        Ok(store)
    }
}
impl Reader for MemoryStore {
    fn get(&mut self, key: &Key) -> Result<Option<Item>> {
        Ok(self.0.get(key).cloned())
    }
}
impl Collection for MemoryStore {
    fn children(
        &mut self,
        kt: &str,
        parent: Option<&Key>,
        limit: usize,
        offset: usize,
    ) -> Result<Vec<Item>> {
        page(kt, limit, offset)?;
        let mut keys: Vec<_> = self
            .0
            .keys()
            .filter(|key| key.kt() == kt && key.parent().as_ref() == parent)
            .collect();
        keys.sort_by_cached_key(|key| key.token());
        Ok(keys
            .into_iter()
            .skip(offset)
            .take(limit)
            .map(|k| self.0[k].clone())
            .collect())
    }
}

impl Store for MemoryStore {
    fn create(&mut self, item: &Item) -> Result<()> {
        if self.0.contains_key(item.key()) {
            return Err(Error::Duplicate);
        }
        self.0.insert(item.key().clone(), item.clone());
        Ok(())
    }
    fn replace(&mut self, expected: &Item, replacement: &Item) -> Result<()> {
        same(expected, replacement)?;
        if self.0.get(expected.key()) != Some(expected) {
            return Err(Error::Conflict);
        }
        self.0.insert(expected.key().clone(), replacement.clone());
        Ok(())
    }
    fn remove(&mut self, expected: &Item) -> Result<()> {
        if self.0.get(expected.key()) != Some(expected) {
            return Err(Error::Conflict);
        }
        self.0.remove(expected.key());
        Ok(())
    }
}

/// Atomically create a new snapshot in a trusted local directory. No overwrite.
pub fn save_snapshot(path: &Path, items: &[Item]) -> Result<()> {
    let data = dumps(items)?;
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut file = tempfile::NamedTempFile::new_in(parent)?;
    file.write_all(data.as_bytes())?;
    file.as_file().sync_all()?;
    file.persist_noclobber(path)
        .map_err(|err| match err.error.kind() {
            ErrorKind::AlreadyExists => Error::Duplicate,
            _ => Error::Io(err.error),
        })?;
    Ok(())
}

impl<S: Store + ?Sized> Store for &mut S {
    fn create(&mut self, item: &Item) -> Result<()> {
        (**self).create(item)
    }
    fn replace(&mut self, expected: &Item, replacement: &Item) -> Result<()> {
        (**self).replace(expected, replacement)
    }
    fn remove(&mut self, expected: &Item) -> Result<()> {
        (**self).remove(expected)
    }
}

/// Copy a complete item, verify both sides and retain the original.
/// Returns false for an identical retry. Requires authoritative reads.
pub fn copy_verified(
    source: &mut dyn Reader,
    destination: &mut dyn Store,
    key: &Key,
) -> Result<bool> {
    let original = source.get(key)?.ok_or(Error::Conflict)?;
    if original.key() != key {
        return Err(Error::Conflict);
    }
    let created = match destination.create(&original) {
        Ok(()) => true,
        Err(Error::Duplicate) => false,
        Err(e) => return Err(e),
    };
    if destination.get(key)?.as_ref() != Some(&original)
        || source.get(key)?.as_ref() != Some(&original)
    {
        return Err(Error::Conflict);
    }
    Ok(created)
}

/// A trusted local directory with cooperating writers. This layout is shared with Python.
pub struct FileStore(std::path::PathBuf);
impl FileStore {
    pub fn new(root: impl AsRef<Path>) -> Result<Self> {
        std::fs::create_dir_all(&root)?;
        Ok(Self(root.as_ref().canonicalize()?))
    }
    pub fn path(&self, key: &Key) -> std::path::PathBuf {
        use sha2::{Digest, Sha256};
        let digest = hex::encode(Sha256::digest(key.token().as_bytes()));
        self.0.join(&digest[..2]).join(format!("{digest}.json"))
    }
    fn lock(&self) -> Result<std::fs::File> {
        let file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .read(true)
            .open(self.0.join(".fjell.lock"))?;
        file.lock()?;
        Ok(file)
    }
    fn publish(&self, item: &Item, replace: bool) -> Result<()> {
        let path = self.path(item.key());
        let parent = path.parent().ok_or(Error::Invalid("missing directory"))?;
        std::fs::create_dir_all(parent)?;
        let mut file = tempfile::NamedTempFile::new_in(parent)?;
        file.write_all(item.to_json().as_bytes())?;
        file.as_file().sync_all()?;
        if replace {
            file.persist(path).map_err(|err| Error::Io(err.error))?;
        } else {
            file.persist_noclobber(path)
                .map_err(|err| match err.error.kind() {
                    ErrorKind::AlreadyExists => Error::Duplicate,
                    _ => Error::Io(err.error),
                })?;
        }
        Ok(())
    }
}
impl Reader for FileStore {
    fn get(&mut self, key: &Key) -> Result<Option<Item>> {
        let text = match std::fs::read_to_string(self.path(key)) {
            Ok(text) => text,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e.into()),
        };
        let item = Item::from_json(&text)?;
        check(item.key() == key, "file identity mismatch")?;
        Ok(Some(item))
    }
}
impl Store for FileStore {
    fn create(&mut self, item: &Item) -> Result<()> {
        let _lock = self.lock()?;
        self.publish(item, false)
    }
    fn replace(&mut self, expected: &Item, replacement: &Item) -> Result<()> {
        same(expected, replacement)?;
        let _lock = self.lock()?;
        if self.get(expected.key())?.as_ref() != Some(expected) {
            return Err(Error::Conflict);
        }
        self.publish(replacement, true)
    }
    fn remove(&mut self, expected: &Item) -> Result<()> {
        let _lock = self.lock()?;
        if self.get(expected.key())?.as_ref() != Some(expected) {
            return Err(Error::Conflict);
        }
        std::fs::remove_file(self.path(expected.key()))?;
        Ok(())
    }
}
