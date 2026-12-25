# Verify fjell 0.1.0-alpha.2

## Reproduce from source

[Baseline 0.1.0-alpha.2 at 84de44e6d147](https://github.com/fjellgrunn/rust/tree/84de44e6d1474f5399e85b40e31bd883640a7394) · [Evidence file](https://github.com/fjellgrunn/rust/blob/84de44e6d1474f5399e85b40e31bd883640a7394/tests/components.rs)

Run source checks only from a clean, trusted checkout. An installed package may omit the test suite. Read the test file, fixtures, hooks and service requirements before running any commands. Installation may download dependencies and execute project build steps.

Use Rust 1.89+ and the checked lockfile. Inspect feature flags and ignored cases. Test optional drivers independently.

```sh
cargo test --locked --features sqlite --test components
```

## Test the consumer separately

The following is a proposed application exercise. The linked source check covers one part of the problem. It cannot certify the consuming application.

1. Read Cargo.lock and the feature table. Use one typed key with a memory reader and one explicitly enabled local adapter.
2. **Observe success.** Both paths return the same requested identity. A missing value is distinguishable from an operation error.
3. **Break one assumption.** Test a stale replacement and retain the winning record. Check the dependency graph for duplicate revisions of shared types.
4. **Check the boundary.** A feature combination that compiles has yet to demonstrate transaction behavior. Name the driver and backend used by the test.

Start with an assertion that fails for the intended reason. A missing tool, permission failure or skipped case cannot serve as that failure. Restore the correct implementation, repeat both checks and keep the failing fixture in the suite.

## Handoff

Return the command with feature flags, relevant Cargo revisions, observed outcomes and any optional tests that did not run.

Record the revision, runtime, command, exit status and skipped services. Separate the observed baseline, the observed application result and what remains unverified. Stop when the version or surface differs from the one reviewed. Request an updated source reference before proceeding.

[Integration](use.md) · [Machine contract](../FJELL_AGENT.json)
