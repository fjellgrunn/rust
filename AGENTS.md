# Using fjell 0.1.0-alpha.2 with an agent

Use the Rust integration crate to test how a single key type crosses several optional backends in one dependency graph.

**Read first.** Open [FJELL_AGENT.json](FJELL_AGENT.json) beside this file. Check `distribution` against the application before selecting `Cargo.toml`, `src/lib.rs`. This source preview uses pinned Git revisions. Check the exact commit before relying on an API or feature.

Inspect re-exports, explicit backend features and the exact revisions of the shared traits. Use cargo tree to explain why two types with the same spelling might fail to unify.

**Skip it when appropriate.** Choose the individual crate for a service that only needs one interface. Enable only features the service actually uses.

**First test.** Test a stale replacement and retain the winning record. Check the dependency graph for duplicate revisions of shared types.

Choose the [API references](agent/api.md), [integration guide](agent/use.md), [verification steps](agent/verify.md) or [task instructions](agent/SKILL.md). Use the source instructions only in a matching checkout. This guidance grants no access or permission to change a service.

---

## Working in the source repository

The following project notes apply to the source checkout. Some commands and links refer to tests or tools omitted from installed packages. Check the cited revision before comparing results.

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
