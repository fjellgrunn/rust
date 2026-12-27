# Fjell for Rust

Fjell provides Rust types for records and keys, storage adapters, validation and a client API. This integration project pins 15 components and tests how they work together. You can use [the key types](https://github.com/fjellgrunn/rust-types) or [the SQL adapter](https://github.com/fjellgrunn/rust-lib-sql) independently.

**Source preview 0.1.0-alpha.2.** Install the project from source with Rust 1.89+, Cargo and Git. The examples below use the repository’s fixtures. The first install needs network access.

[Component versions](docs/components.md) · [Key and storage contract](docs/contract.md) · [SQLite QuickStart](https://getfjell.com/getting-started.html?language=rust#sqlite) · [Language support](https://getfjell.com/languages.html?language=rust#matrix)

## Run the examples

The [account example](examples/account.rs) reads one entry through a typed route and a scoped cache. The [SQLite example](examples/journey.rs) enables the `sqlite` feature and needs a C compiler for the bundled driver.

```sh
git clone https://github.com/fjellgrunn/rust.git fjell-rust
cd fjell-rust
cargo test --locked
cargo run --locked --example account
cargo run --locked --features sqlite --example journey
```

The account example prints a route ending in `/entries/0` and a JSON response with `amountMinor` set to `-1250` and `currency` set to `USD`.

<a id="a-ledger-entry-belongs-to-one-statement"></a>

## Read and replace a record

Save this code as `examples/entry_read.rs` in the checkout and run `cargo run --locked --example entry_read` from the project root.

```rust
use fjell::{Key, MemoryStore, Reader, Store, loads};
use serde_json::json;

fn main() -> fjell::Result<()> {
    let account = Key::new("account", "acct-7")?;
    let statement = account.child("statement", "2026-11")?;
    let entry = statement.child("entry", 0)?;
    let items = loads(include_str!("../fixtures/items.json"))?;
    let mut db = MemoryStore::from_items(&items)?;

    let original = db.get(&entry)?.expect("fixture entry");
    assert_eq!(original.reference("merchant")?, Some(Key::new("merchant", "m-9")?));
    assert_eq!(original.data()["amountMinor"], -1250);

    let other = Key::new("account", "acct-8")?.child("statement", "2026-11")?;
    assert_eq!(db.get(&other.child("entry", 0)?)?, None);

    let changed = original.with_field("category", json!("reference"))?;
    db.replace(&original, &changed)?;
    assert_eq!(db.get(&entry)?.as_ref(), Some(&changed));
    println!("{}", changed.data()["category"].as_str().unwrap());
    Ok(())
}
```

The program prints `reference`. It changes the category of entry `0` for account `acct-7` and statement `2026-11` in memory. The same entry number under `acct-8` has no record in this fixture. Its merchant is an independent reference.

`replace` requires the previously read Item. If another writer has changed the record, read it again and resolve the conflict before retrying.

<a id="what-is-implemented"></a>

## Supported operations

- Validated primary and contained keys, immutable JSON snapshots, managed events,
  references, aggregation envelopes and duplicate-safe snapshot parsing.
- Reader and Store traits with create-only and conditional replacement and deletion.
  MemoryStore and FileStore are included. SqliteStore and PostgresStore use the
  optional sqlite and postgres features. SQL stores borrow a connection or transaction
  from the caller. Use initialize only on a new dedicated schema.
- Collection paging for memory and SQL. copy_verified for one full Item at a time.
  No automatic source deletion. The file layout is intended for a trusted local
  filesystem with cooperating writers.
- A scoped cache, registry and typed GET routes with an allowlisted projection,
  simple injectable client transport and logging via the log facade. The application
  supplies network transport, credentials and authorization.
- [Account](examples/account.rs) can read the five-item snapshot produced by
  [Fjell Python](https://github.com/fjellgrunn/python). [Conditional writes](examples/journey.rs)
  tries duplicates and stale mutations. [Exchange](examples/exchange.rs) verifies
  cross-language file and SQLite reads.

- The optional firestore and gcs features expose REST adapters that accept a
  host-supplied authenticated transport. The [emulator exchange](examples/cloud_exchange.rs)
  is limited to isolated loopback services. See [playbooks](docs/playbooks.md).
- [Rust graph API](https://github.com/fjellgrunn/rust-graph-api) evaluates bounded
  selections over an ordered snapshot. The TypeScript graph also supports async readers.

This preview covers a subset of the TypeScript query and hook surface. Host applications
supply the HTTP server and UI. See the [Rust, PostgreSQL and React example](https://github.com/fjellgrunn/example-rust-react).
Driver-specific SQL failures use `Error::Backend`. Callers that directly open connections
can use a separate driver error or a boxed error in the outer application function.

[Agent instructions](AGENTS.md) · [Playbooks](docs/playbooks.md) · [Fjell](https://getfjell.com/)
