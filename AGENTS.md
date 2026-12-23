# Working on Fjell Rust

Read docs/contract.md and docs/playbooks.md before changing storage or identity.

1. Run cargo fmt --check, cargo clippy --all-features --all-targets -- -D warnings,
   cargo test --locked and cargo test --locked --all-features.
2. The PostgreSQL exercise requires an isolated local database and an explicit test
   flag. Do not supply a production connection. Record any skipped services.
3. Keep ID types and ordered locations intact. Compare fixtures with fjellgrunn/python
   and fjellgrunn/graph-api. A failure must not overwrite the last good record.
4. Confirm optional SQL features build independently. Run the examples and inspect
   cargo package --list before handoff. Include the agent guides and fixtures.
5. Report evidence, untested backends and remaining risks. Do not publish as part of
   verification.

This repository is the integration entry point. See [component ownership](docs/components.md).
Keep implementations in their individual repositories. For changes to pins, test a fresh
installation that fetches reviewed revisions from GitHub and check the public imports.
The component builds and this integration suite serve different purposes. Run both.
