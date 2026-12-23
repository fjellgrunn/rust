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

pub use fjell_cache::Cache;
pub use fjell_client_api::Client;
pub use fjell_core::{Collection, Reader, Store, copy_verified};
pub use fjell_graph_api::Graph;
pub use fjell_http_api::{IdType, Response, Route, Segment};
pub use fjell_lib::{Library, MemoryStore};
#[cfg(feature = "firestore")]
pub use fjell_lib_firestore::Firestore;
pub use fjell_lib_fs::{FileStore, save_snapshot};
#[cfg(feature = "gcs")]
pub use fjell_lib_gcs::Gcs;
#[cfg(feature = "postgres")]
pub use fjell_lib_sql::PostgresStore;
#[cfg(feature = "sqlite")]
pub use fjell_lib_sql::SqliteStore;
pub use fjell_logging as logging;
pub use fjell_registry::Registry;
pub use fjell_router::Endpoint;
pub use fjell_types::{Error, Id, Item, Key, Location, Result, dumps, loads};
pub use fjell_validation as validation;
