# Component repositories

This integration crate brings together independently developed Fjell components. Each source repository owns its implementation, verification workflow, agent guidance and playbooks. Use Git to fetch this preview. The links below record the revisions used here.

| Component | Responsibility | Revision | Build history |
| --- | --- | --- | --- |
| [rust-types](https://github.com/fjellgrunn/rust-types) | Item, key, identity and wire data | [30fabcb25](https://github.com/fjellgrunn/rust-types/commit/30fabcb2547019050ce87bb88fb2a0e5c5b86843) | [CI](https://github.com/fjellgrunn/rust-types/actions) |
| [rust-logging](https://github.com/fjellgrunn/rust-logging) | Operation and outcome logging | [d1687c7ca](https://github.com/fjellgrunn/rust-logging/commit/d1687c7cae0b01e9143d5eb0c73eff31b743f9d8) | [CI](https://github.com/fjellgrunn/rust-logging/actions) |
| [rust-validation](https://github.com/fjellgrunn/rust-validation) | Coordinates and snapshot checks | [3a6840a1b](https://github.com/fjellgrunn/rust-validation/commit/3a6840a1b4d2cd8f3fe49d2b20e1df134fb1c66f) | [CI](https://github.com/fjellgrunn/rust-validation/actions) |
| [rust-core](https://github.com/fjellgrunn/rust-core) | Reader, Store, Collection and verified copy | [a602d1ae9](https://github.com/fjellgrunn/rust-core/commit/a602d1ae9855724473ce6608e3fe611f3bc51943) | [CI](https://github.com/fjellgrunn/rust-core/actions) |
| [rust-registry](https://github.com/fjellgrunn/rust-registry) | Scoped reader lookup | [a64de8951](https://github.com/fjellgrunn/rust-registry/commit/a64de8951554f4fc14690a2f9b87557ae84cc225) | [CI](https://github.com/fjellgrunn/rust-registry/actions) |
| [rust-lib](https://github.com/fjellgrunn/rust-lib) | Memory store and domain write policy | [a312afbd9](https://github.com/fjellgrunn/rust-lib/commit/a312afbd9ae31ae1521e5e6417519af0c1c408ea) | [CI](https://github.com/fjellgrunn/rust-lib/actions) |
| [rust-lib-fs](https://github.com/fjellgrunn/rust-lib-fs) | Guarded filesystem store | [4c1dc8e8f](https://github.com/fjellgrunn/rust-lib-fs/commit/4c1dc8e8f7fbb4944d07d4904f067c4853ce59cd) | [CI](https://github.com/fjellgrunn/rust-lib-fs/actions) |
| [rust-lib-sql](https://github.com/fjellgrunn/rust-lib-sql) | PostgreSQL and SQLite stores | [730a0b8be](https://github.com/fjellgrunn/rust-lib-sql/commit/730a0b8bef386e710f690081aa667719a875a0b2) | [CI](https://github.com/fjellgrunn/rust-lib-sql/actions) |
| [rust-lib-firestore](https://github.com/fjellgrunn/rust-lib-firestore) | Document store | [a88a1b828](https://github.com/fjellgrunn/rust-lib-firestore/commit/a88a1b828226c6e729f90bbbef45ca0c00f1308a) | [CI](https://github.com/fjellgrunn/rust-lib-firestore/actions) |
| [rust-lib-gcs](https://github.com/fjellgrunn/rust-lib-gcs) | Object store | [d39af1524](https://github.com/fjellgrunn/rust-lib-gcs/commit/d39af15244cb974a2b3971950f3c42b1cebabd7b) | [CI](https://github.com/fjellgrunn/rust-lib-gcs/actions) |
| [rust-http-api](https://github.com/fjellgrunn/rust-http-api) | Typed route and response | [498540b43](https://github.com/fjellgrunn/rust-http-api/commit/498540b438e82639729866843aef83e8643cbca2) | [CI](https://github.com/fjellgrunn/rust-http-api/actions) |
| [rust-client-api](https://github.com/fjellgrunn/rust-client-api) | Injected GET transport | [e58017280](https://github.com/fjellgrunn/rust-client-api/commit/e580172809e3701b54402ae8a73379f7b63ae33b) | [CI](https://github.com/fjellgrunn/rust-client-api/actions) |
| [rust-router](https://github.com/fjellgrunn/rust-router) | Authorized GET projection | [6f4b3e274](https://github.com/fjellgrunn/rust-router/commit/6f4b3e274ac1b4edabcd86568efbf7112e12c906) | [CI](https://github.com/fjellgrunn/rust-router/actions) |
| [rust-cache](https://github.com/fjellgrunn/rust-cache) | Scoped TTL and LRU cache | [9492e1572](https://github.com/fjellgrunn/rust-cache/commit/9492e15725e1e73d728e43e8f84a36f7ad71031f) | [CI](https://github.com/fjellgrunn/rust-cache/actions) |
| [rust-graph-api](https://github.com/fjellgrunn/rust-graph-api) | Bounded graph projections | [2a948e77f](https://github.com/fjellgrunn/rust-graph-api/commit/2a948e77f5e712af5c440107c008a68d3f10cd5e) | [CI](https://github.com/fjellgrunn/rust-graph-api/actions) |

## Update one component

1. Start in the component repository. Add a regression and run its local and isolated tests. Check the agent instructions and the documented storage or API boundary.
2. Starting at the changed dependency, update all consumers in dependency order. Use a reviewed commit for each direct dependency. Check for duplicate type definitions. A shared interface must have one identity throughout the installed graph.
3. Update this integration manifest, the revision table above and any lockfile together. Verify a clean checkout over HTTPS. Run this repository’s examples and integration tests with each supported optional backend.
4. If verification fails, restore the previous manifest, revision table and lockfile together. Keep customer stores untouched throughout the rehearsal.

Review the [language comparison](https://getfjell.com/languages.html) and [component map](https://getfjell.com/architecture.html).
