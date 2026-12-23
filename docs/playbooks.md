# Agent playbooks

## Implement a storage boundary

1. Implement Reader first. Read both a primary key and a nested key with zero IDs.
   Reject mismatches between the requested key and stored JSON. Treat missing data
   separately from a failed request.
2. Implement Store with exclusive create and a conditional mutation. If comparing the
   old value and writing are separate, guard the write with the version or raw value
   just read. A read followed by an unconditional write loses a race.
3. Use the shared crud suite in tests/contract.rs. Test conflicting owners, stale
   snapshots, retries and reopened data after failure. Implement Collection only for
   readers that guarantee the documented order and scope.
4. Verify each Cargo feature independently. Test PostgreSQL in a local disposable
   database using FJELL_TEST_DSN and
   `cargo test --locked --features postgres postgres_temp -- --ignored`.
   The test runs inside a rolled-back transaction with a temporary search path.

## Rehearse a transfer

Use synthetic data in an empty directory. The source remains authoritative until the
application explicitly switches over. Run `cargo run --example journey --features sqlite`.
Expect a successful first copy, a verified retry and an unchanged source. A mismatch
requires investigation. Re-read both sides uncached. Copying one key does not copy
references, children, indexes, permissions or change history outside that Item.

## Read Python data in Rust

From a Rust checkout with the sibling Python port installed, run the following in one
shell. The script creates a new temporary directory and leaves it for inspection.

```sh
export SAMPLE_DIR="$(mktemp -d)"
python - <<'PY'
import os, sqlite3
from pathlib import Path
from fjell import FileStore, SqlStore, loads
root = Path(os.environ["SAMPLE_DIR"])
db = sqlite3.connect(root / "items.db")
sql = SqlStore(db)
sql.initialize()
files = FileStore(root / "files")
for item in loads(Path("fixtures/items.json").read_text()):
    sql.create(item)
    files.create(item)
db.commit()
db.close()
PY
cargo run --locked --features sqlite --example exchange -- "$SAMPLE_DIR"
python - <<'PY'
import os
from pathlib import Path
from fjell import loads
assert loads((Path(os.environ["SAMPLE_DIR"]) / "checked.json").read_text()) == loads(Path("fixtures/items.json").read_text())
PY
```

A second invocation against the same output is expected to fail with Duplicate.
For a third consumer, run the graph-api repository’s examples/account.mjs with the
path to checked.json and compare parsed JSON with its fixtures/result.json.

## Add an API projection

Define collections root first. Register the reader with the leaf type first. Derive
permissions from the authenticated caller. Start with no selected fields. Test
cross-account reads, private actor data, nested fields, denied references, stale cache
fills, and the difference between eviction and hard deletion. Record the version of
the projected representation. Never use a response projection as a storage replacement.
