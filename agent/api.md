# Source map · fjell 0.1.0-alpha.2

Check `fjell` in Cargo.lock. The default crate name in source is `fjell`. Check for a local dependency rename in Cargo.toml.

## Start here

- [`Cargo.toml`](https://github.com/fjellgrunn/rust/blob/84de44e6d1474f5399e85b40e31bd883640a7394/Cargo.toml) · file
- [`src/lib.rs`](https://github.com/fjellgrunn/rust/blob/84de44e6d1474f5399e85b40e31bd883640a7394/src/lib.rs) · file

Inspect re-exports, explicit backend features and the exact revisions of the shared traits. Use cargo tree to explain why two types with the same spelling might fail to unify.

Use these anchors to inspect the declarations and the relevant examples in a single revision. A file path is a reference for reading source. It does not grant a supported deep import. Confirm argument and return types before editing the caller.

## Read a check before implementing

- [`domain_and_graph_share_types`](https://github.com/fjellgrunn/rust/blob/84de44e6d1474f5399e85b40e31bd883640a7394/tests/components.rs#L5)

The [reference file](https://github.com/fjellgrunn/rust/blob/84de44e6d1474f5399e85b40e31bd883640a7394/tests/components.rs) comes from `84de44e6d1474f5399e85b40e31bd883640a7394`. Its SHA-256 is `e755db900cddb3f5583d2966f01df81596264c1b7bda140d3181a07640c216b2`. Compare the complete file at that commit with the recorded bytes if there is a version discrepancy.

## Catch the wrong result

Test a stale replacement and retain the winning record. Check the dependency graph for duplicate revisions of shared types.

[Run the source checks](verify.md) · [Plan an integration](use.md)
