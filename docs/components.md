# Component repositories

This integration crate brings together independently developed Fjell components. Each source repository owns its implementation, verification workflow, agent guidance and playbooks. Use Git to fetch this preview. The links below record the revisions used here.

| Component | Responsibility | Revision | Build history |
| --- | --- | --- | --- |
| [rust-types](https://github.com/fjellgrunn/rust-types) | Item, key, identity and wire data | [8144ad7eb](https://github.com/fjellgrunn/rust-types/commit/8144ad7eb88e73355369874c2d8804a535d7ad74) | [CI](https://github.com/fjellgrunn/rust-types/actions) |
| [rust-logging](https://github.com/fjellgrunn/rust-logging) | Operation and outcome logging | [d1687c7ca](https://github.com/fjellgrunn/rust-logging/commit/d1687c7cae0b01e9143d5eb0c73eff31b743f9d8) | [CI](https://github.com/fjellgrunn/rust-logging/actions) |
| [rust-validation](https://github.com/fjellgrunn/rust-validation) | Coordinates and snapshot checks | [749503360](https://github.com/fjellgrunn/rust-validation/commit/7495033607c19c51827d0789d8ab20b521724bf6) | [CI](https://github.com/fjellgrunn/rust-validation/actions) |
| [rust-core](https://github.com/fjellgrunn/rust-core) | Reader, Store, Collection and verified copy | [933b8392e](https://github.com/fjellgrunn/rust-core/commit/933b8392ed0484910da5042ee950748f335bf53f) | [CI](https://github.com/fjellgrunn/rust-core/actions) |
| [rust-registry](https://github.com/fjellgrunn/rust-registry) | Scoped reader lookup | [ccdf5a537](https://github.com/fjellgrunn/rust-registry/commit/ccdf5a5375525a8d9ff0a002664a8ddcf52ea6e2) | [CI](https://github.com/fjellgrunn/rust-registry/actions) |
| [rust-lib](https://github.com/fjellgrunn/rust-lib) | Memory store and domain write policy | [7fbb68527](https://github.com/fjellgrunn/rust-lib/commit/7fbb68527eb92a17932a58b4f026c9918487a589) | [CI](https://github.com/fjellgrunn/rust-lib/actions) |
| [rust-lib-fs](https://github.com/fjellgrunn/rust-lib-fs) | Guarded filesystem store | [f2080d7c7](https://github.com/fjellgrunn/rust-lib-fs/commit/f2080d7c77e7334ceaddb085259b0dbcb1e172ca) | [CI](https://github.com/fjellgrunn/rust-lib-fs/actions) |
| [rust-lib-sql](https://github.com/fjellgrunn/rust-lib-sql) | PostgreSQL and SQLite stores | [1b30fde89](https://github.com/fjellgrunn/rust-lib-sql/commit/1b30fde89f22ed0421f109a129c4133d8444e989) | [CI](https://github.com/fjellgrunn/rust-lib-sql/actions) |
| [rust-lib-firestore](https://github.com/fjellgrunn/rust-lib-firestore) | Document store | [9602a6e23](https://github.com/fjellgrunn/rust-lib-firestore/commit/9602a6e23ea1cf5be2be18233184391ec860bfe6) | [CI](https://github.com/fjellgrunn/rust-lib-firestore/actions) |
| [rust-lib-gcs](https://github.com/fjellgrunn/rust-lib-gcs) | Object store | [3bc5a2afa](https://github.com/fjellgrunn/rust-lib-gcs/commit/3bc5a2afa4742a73c62ff4a667ef47222e62142d) | [CI](https://github.com/fjellgrunn/rust-lib-gcs/actions) |
| [rust-http-api](https://github.com/fjellgrunn/rust-http-api) | Typed route and response | [f319732cf](https://github.com/fjellgrunn/rust-http-api/commit/f319732cf69709b5fe8ffde625d159684af6cd2c) | [CI](https://github.com/fjellgrunn/rust-http-api/actions) |
| [rust-client-api](https://github.com/fjellgrunn/rust-client-api) | Injected GET transport | [b7c49edc8](https://github.com/fjellgrunn/rust-client-api/commit/b7c49edc8b292088f8dfb81590aeea30bfb2258c) | [CI](https://github.com/fjellgrunn/rust-client-api/actions) |
| [rust-router](https://github.com/fjellgrunn/rust-router) | Authorized GET projection | [0d17f4b9d](https://github.com/fjellgrunn/rust-router/commit/0d17f4b9d4c51ac78c13a50a0523ac303ae7ee0b) | [CI](https://github.com/fjellgrunn/rust-router/actions) |
| [rust-cache](https://github.com/fjellgrunn/rust-cache) | Scoped TTL and LRU cache | [b73e943a9](https://github.com/fjellgrunn/rust-cache/commit/b73e943a92150e3ea6c675d1fadc1c7c0e95776b) | [CI](https://github.com/fjellgrunn/rust-cache/actions) |
| [rust-graph-api](https://github.com/fjellgrunn/rust-graph-api) | Bounded graph projections | [33301cd0a](https://github.com/fjellgrunn/rust-graph-api/commit/33301cd0a5e42229bd693c69929448958c8fd5cf) | [CI](https://github.com/fjellgrunn/rust-graph-api/actions) |

## Update one component

1. Start in the component repository. Add a regression and run its local and isolated tests. Check the agent instructions and the documented storage or API boundary.
2. Starting at the changed dependency, update all consumers in dependency order. Use a reviewed commit for each direct dependency. Check for duplicate type definitions. A shared interface must have one identity throughout the installed graph.
3. Update this integration manifest, the revision table above and any lockfile together. Verify a clean checkout over HTTPS. Run this repository’s examples and integration tests with each supported optional backend.
4. If verification fails, restore the previous manifest, revision table and lockfile together. Keep customer stores untouched throughout the rehearsal.

Review the [language comparison](https://getfjell.com/languages.html) and [component map](https://getfjell.com/architecture.html).
