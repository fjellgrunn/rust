[![Fjell Rust · Language guide. Build with the Rust libraries.](https://raw.githubusercontent.com/fjellgrunn/.github/852d51c72c2be6148576036a765d66b113c54f45/art/rust.jpg)](https://getfjell.com/languages.html#rust)

[Field guide](https://getfjell.com/languages.html#rust) · [Library map](https://getfjell.com/architecture.html) · [For agents](https://getfjell.com/agents.html)

# Fjell for Rust

> Run the Rust examples to compare storage representations. Start with a single crate when you only need typed keys or one adapter.

**[Browse the 15 integrated components](docs/components.md)** · [Language comparison](https://getfjell.com/languages.html) · [Agent playbooks](docs/playbooks.md)

Use this repository for the integrated API, examples and cross-component tests. Each
component has its own source, dependencies, documentation and CI. This checkout pins
tested Git revisions. Install just [types](https://github.com/fjellgrunn/rust-types) or
[one storage adapter](https://github.com/fjellgrunn/rust-lib-sql) when that is all your application needs.


**Source preview · Rust 1.89+ · Apache-2.0.** An Item with a primary or composite key
can cross a storage or API boundary without losing its identity. This crate starts with
a small, synchronous subset of Fjell 5. Use a local checkout. No crates.io release is
assumed.

```sh
cargo test --locked
cargo run --locked --example account
cargo run --locked --features sqlite --example journey
```

## A ledger entry belongs to one statement

```rust
use fjell::{Key, MemoryStore, Reader, Store, loads};
use serde_json::json;

fn main() -> fjell::Result<()> {
    let account = Key::new("account", "acct-7")?;
    let statement = account.child("statement", "2026-11")?;
    let entry = statement.child("entry", 0)?;
    let items = loads(include_str!("fixtures/items.json"))?;
    let mut db = MemoryStore::from_items(&items)?;
    let original = db.get(&entry)?.expect("fixture entry");
    assert_eq!(original.reference("merchant")?, Some(Key::new("merchant","m-9")?));
    let changed = original.with_field("category", json!("reference"))?;
    db.replace(&original, &changed)?;
    assert_eq!(db.get(&entry)?, Some(changed));
    Ok(())
}
```

The entry has a local number, a statement and an account. Its merchant has its own
key. Assigning a different merchant changes the reference. Moving the entry to another
statement changes its identity. Read [the contract](docs/contract.md).

## What is implemented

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
  [Fjell Python](https://github.com/fjellgrunn/python). [Journey](examples/journey.rs)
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
