//! A portable subset of Fjell 5 for Rust.
//!
//! Keys carry their nearest parent first. The reader trait lets an application
//! move a read between a database, an HTTP client and a scoped cache.
//!
//! ```
//! use fjell::Key;
//! let account = Key::new("account", "acct-7")?;
//! let statement = account.child("statement", "2026-11")?;
//! let entry = statement.child("entry", 0)?;
//! assert_eq!(entry.parent(), Some(statement));
//! # Ok::<(), fjell::Error>(())
//! ```
#![forbid(unsafe_code)]

mod model;
mod service;
#[cfg(any(feature = "sqlite", feature = "postgres"))]
mod sql;
mod store;

pub use model::{Id, Item, Key, Location, dumps, loads};
pub use service::{Cache, Client, Endpoint, IdType, Registry, Response, Route, Segment};
#[cfg(feature = "postgres")]
pub use sql::PostgresStore;
#[cfg(feature = "sqlite")]
pub use sql::SqliteStore;
pub use store::{Collection, FileStore, MemoryStore, Reader, Store, copy_verified, save_snapshot};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("invalid Fjell data: {0}")]
    Invalid(&'static str),
    #[error("duplicate key")]
    Duplicate,
    #[error("missing or stale snapshot")]
    Conflict,
    #[error("GET failed ({0})")]
    Http(u16),
    #[error("file operation failed")]
    Io(#[from] std::io::Error),
    #[cfg(feature = "sqlite")]
    #[error("SQLite operation failed")]
    Sqlite(#[from] rusqlite::Error),
    #[cfg(feature = "postgres")]
    #[error("PostgreSQL operation failed")]
    Postgres(#[from] postgres::Error),
}
pub type Result<T> = std::result::Result<T, Error>;

pub(crate) fn check(ok: bool, reason: &'static str) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(Error::Invalid(reason))
    }
}
