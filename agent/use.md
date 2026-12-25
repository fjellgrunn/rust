# Rust integration in Rust · fjell 0.1.0-alpha.2

Use the Rust integration crate to test how a single key type crosses several optional backends in one dependency graph.

## Check the fit

Choose the individual crate for a service that only needs one interface. Enable only features the service actually uses.

A feature combination that compiles has yet to demonstrate transaction behavior. Name the driver and backend used by the test.

## Locate the implementation

Use Cargo.lock and cargo metadata to locate the selected crate source. Check the Git revision and active features, including transitive features. The expected entry in the distributed project is `AGENTS.md`. If an older artifact has no guide, compare the version and revision with the [reference checkout](https://github.com/fjellgrunn/rust/tree/84de44e6d1474f5399e85b40e31bd883640a7394). Use the matching guide as an external reference.

This source preview uses pinned Git revisions. Check the exact commit before relying on an API or feature.

## Start with the public surface

`Cargo.toml`, `src/lib.rs`

Inspect re-exports, explicit backend features and the exact revisions of the shared traits. Use cargo tree to explain why two types with the same spelling might fail to unify.

Find the relevant definitions in [the source map](api.md). Inspect [the source example or test](https://github.com/fjellgrunn/rust/blob/84de44e6d1474f5399e85b40e31bd883640a7394/tests/components.rs) for concrete argument shapes. Confirm imports with the package's own exports. Avoid paths inside an implementation just because an example can reach them from its source checkout.

## Ask for a bounded change

Read Cargo.lock and the feature table. Use one typed key with a memory reader and one explicitly enabled local adapter.

Keep application policy separate from what a library demonstrates. Both paths return the same requested identity. A missing value is distinguishable from an operation error. Confirm the counterexample in [the verification guide](verify.md) before enabling the change.

## Give the agent a starting point

In a project-aware coding tool such as Claude Code, point to the exact installed directory. In ChatGPT, share the contract file, public declarations or cited test, and a small synthetic input. Omit customer data and credentials. Without a runner, ask for a test and label its result as predicted.

> Read the installed fjell manifest and FJELL_AGENT.json or the attached copies. State the revision and one reason to skip this dependency. Read Cargo.lock and the feature table. Use one typed key with a memory reader and one explicitly enabled local adapter. First propose a failing check. Test a stale replacement and retain the winning record. Check the dependency graph for duplicate revisions of shared types. Use only synthetic data. Ask before any external write or new service. Separate predictions from tests you actually ran. Return the command with feature flags, relevant Cargo revisions, observed outcomes and any optional tests that did not run.

[Read the machine contract](../FJELL_AGENT.json) · [Open the workflow](SKILL.md)
