//! A verified transfer between stores, with a deliberately stale write.
use fjell::{
    Cache, Error, FileStore, Item, MemoryStore, Reader, Result, Store, copy_verified, loads,
};
use std::time::Duration;

fn verify(store: &mut dyn Store, item: &Item) -> Result<()> {
    let edit = item.with_field("category", "reference".into())?;
    store.create(item)?;
    assert!(matches!(store.create(&edit), Err(Error::Duplicate)));
    store.replace(item, &edit)?;
    assert!(matches!(store.remove(item), Err(Error::Conflict)));
    assert_eq!(store.get(item.key())?.as_ref(), Some(&edit));
    store.remove(&edit)?;
    assert_eq!(store.get(item.key())?, None);
    Ok(())
}

fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let items = loads(include_str!("../fixtures/items.json"))?;
    let entry = &items[2];
    let key = entry.key();
    let mut original = MemoryStore::from_items(&items)?;
    let dir = tempfile::tempdir()?;
    let mut files = FileStore::new(dir.path())?;
    verify(&mut files, entry)?;
    assert!(copy_verified(&mut original, &mut files, key)?);
    assert!(!copy_verified(&mut original, &mut files, key)?);
    #[cfg(feature = "sqlite")]
    {
        let conn = rusqlite::Connection::open_in_memory()?;
        let mut db = fjell::SqliteStore(&conn);
        db.initialize()?;
        verify(&mut db, entry)?;
        assert!(copy_verified(&mut files, &mut db, key)?);
        assert_eq!(db.get(key)?.as_ref(), Some(entry));
    }
    let mut cache = Cache::new(files, Duration::from_secs(30), 128)?;
    assert_eq!(cache.get(key)?.as_ref(), Some(entry));
    cache.invalidate(key);
    assert_eq!(cache.get(key)?.as_ref(), Some(entry));
    assert_eq!(original.get(key)?.as_ref(), Some(entry));
    println!("Entry 0 survived transfer, retry and eviction. Source preserved.");
    Ok(())
}
