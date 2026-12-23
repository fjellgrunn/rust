//! Read only the five known test keys from a Python-created fixture directory.
//! Write an exclusive snapshot alongside it for verification by the other port.
use fjell::{FileStore, Reader, SqliteStore, loads, save_snapshot};
use rusqlite::{Connection, OpenFlags};
use std::{env, path::PathBuf};
fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let root = PathBuf::from(env::args_os().nth(1).expect("pass the fixture directory"));
    let sql = Connection::open_with_flags(root.join("items.db"), OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let mut db = SqliteStore(&sql);
    let mut files = FileStore::new(root.join("files"))?;
    let mut output = vec![];
    for expected in loads(include_str!("../fixtures/items.json"))? {
        let item = files.get(expected.key())?.ok_or(fjell::Error::Conflict)?;
        assert_eq!(db.get(expected.key())?.as_ref(), Some(&item));
        assert_eq!(item, expected);
        output.push(item);
    }
    save_snapshot(&root.join("checked.json"), &output)?;
    Ok(())
}
