# opendal-service-mongodb

[![CI](https://github.com/opendal-contrib/opendal-service-mongodb/actions/workflows/ci.yml/badge.svg)](https://github.com/opendal-contrib/opendal-service-mongodb/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/License-Apache_2.0-blue.svg)](https://github.com/opendal-contrib/opendal-service-mongodb/blob/main/LICENSE)

> **Note:** This project is maintained by the Apache OpenDAL™ PMC as a community-supported out-of-tree component under `opendal-contrib`. It is developed and released independently outside the Apache Software Foundation (ASF) release process. Apache OpenDAL, OpenDAL, and Apache are trademarks of the Apache Software Foundation.

MongoDB and GridFS services for Apache OpenDAL™ (community-supported).

## Crates

| Crate | Path |
| :--- | :--- |
| `opendal-service-mongodb` | [`mongodb`](./mongodb) |
| `opendal-service-gridfs` | [`gridfs`](./gridfs) |

## Development

```shell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
```

## Testing

The live MongoDB and GridFS tests run against the local Compose fixtures in
`fixtures/mongodb` in both no-auth and basic-auth modes:

```shell
./fixtures/mongodb/run-tests.sh
```

Run one service and auth mode at a time with:

```shell
./fixtures/mongodb/run-tests.sh mongodb no-auth
./fixtures/mongodb/run-tests.sh mongodb basic-auth
./fixtures/mongodb/run-tests.sh gridfs no-auth
./fixtures/mongodb/run-tests.sh gridfs basic-auth
```

The script starts the selected Compose variant on a free loopback port with a
unique project name, waits for its MongoDB health check, and removes only its
own containers, network, and volumes on exit. It exports all test settings
explicitly and does not read `.env`. See [`.env.example`](./.env.example) for
the sample variables matching the Compose fixtures.

Prefer the Compose script and run live tests only against disposable resources.
To target another disposable MongoDB deployment, export the `.env.example`
variables in your shell and run the ignored tests directly:

```shell
cargo test -p opendal-service-mongodb --test mongodb -- --ignored
cargo test -p opendal-service-gridfs --test gridfs -- --ignored
```

The direct commands require create/drop permissions, and their tests attempt to
drop their own test databases but can leave them behind on early failure or
interrupted cleanup. The MongoDB command runs its environment-configuration
test, which derives a unique `<database>_test_*` database from
`OPENDAL_MONGODB_DATABASE`. The GridFS command runs five tests: the four older
tests use separate `opendal_gridfs_*` databases independent of
`OPENDAL_GRIDFS_DATABASE` and the upload-failure test also needs `collMod`
privilege; the environment-configuration test derives a unique
`<database>_test_*` database from `OPENDAL_GRIDFS_DATABASE`.

## License

Licensed under the Apache License, Version 2.0. See [LICENSE](https://github.com/opendal-contrib/opendal-service-mongodb/blob/main/LICENSE) and [NOTICE](https://github.com/opendal-contrib/opendal-service-mongodb/blob/main/NOTICE).
