# opendal-service-gridfs

[![CI](https://github.com/opendal-contrib/opendal-service-mongodb/actions/workflows/ci.yml/badge.svg)](https://github.com/opendal-contrib/opendal-service-mongodb/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/License-Apache_2.0-blue.svg)](https://github.com/opendal-contrib/opendal-service-mongodb/blob/main/LICENSE)
[![crates.io](https://img.shields.io/crates/v/opendal-service-gridfs.svg)](https://crates.io/crates/opendal-service-gridfs)
[![docs.rs](https://img.shields.io/docsrs/opendal-service-gridfs)](https://docs.rs/opendal-service-gridfs)

> **Community-maintained:** This project is an independent community project derived from Apache OpenDAL and is developed, maintained, and released independently outside the Apache Software Foundation (ASF). The Apache OpenDAL PMC does not maintain, audit, endorse, provide user support, or handle security/CVE reports for this project. Apache OpenDAL, OpenDAL, and Apache are trademarks of the Apache Software Foundation.

`opendal-service-gridfs` provides access to files stored in MongoDB GridFS for
applications built with Apache OpenDAL™.

## Compatibility

| Crate version | `opendal-core` version | Rust version |
| :--- | :--- | :--- |
| 0.60.0 | 0.60.0 | 1.95 |

## Use with `opendal-core`

Add the split crates directly:

```shell
cargo add opendal-core opendal-service-gridfs
```

Pass a configured service builder to `Operator::new`:

```rust,no_run
use opendal_core::{Operator, OperatorRegistry, Result};
use opendal_service_gridfs::{register_gridfs_service, Gridfs};

fn build_operator(builder: Gridfs) -> Result<Operator> {
    Operator::new(builder)
}

fn build_from_uri() -> Result<Operator> {
    register_gridfs_service(OperatorRegistry::get());
    Operator::from_uri("gridfs://mongo.example.com:27017/app_files/assets/images")
}
```

`register_gridfs_service(OperatorRegistry::get())` registers the `gridfs` scheme
for scheme-driven construction through `Operator::from_uri` and
`Operator::via_iter`. The URI path selects the database, bucket, and optional
root, while the authority supplies the host and optional credentials. Special
characters in credentials and database names must be percent-encoded in the URI.
Direct construction through `Operator::new` does not require registration.

## Documentation

- [Rust API documentation](https://docs.rs/opendal-service-gridfs/0.60.0)
- [crates.io package](https://crates.io/crates/opendal-service-gridfs)

## License

Licensed under the Apache License, Version 2.0. See [LICENSE](https://github.com/opendal-contrib/opendal-service-mongodb/blob/main/LICENSE) and [NOTICE](https://github.com/opendal-contrib/opendal-service-mongodb/blob/main/NOTICE).
