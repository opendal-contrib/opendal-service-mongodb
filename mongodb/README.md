# opendal-service-mongodb

[![CI](https://github.com/opendal-contrib/opendal-service-mongodb/actions/workflows/ci.yml/badge.svg)](https://github.com/opendal-contrib/opendal-service-mongodb/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/License-Apache_2.0-blue.svg)](https://github.com/opendal-contrib/opendal-service-mongodb/blob/main/LICENSE)
[![crates.io](https://img.shields.io/crates/v/opendal-service-mongodb.svg)](https://crates.io/crates/opendal-service-mongodb)
[![docs.rs](https://img.shields.io/docsrs/opendal-service-mongodb)](https://docs.rs/opendal-service-mongodb)

> **Community-maintained:** This project is an independent community project derived from Apache OpenDAL and is developed, maintained, and released independently outside the Apache Software Foundation (ASF). The Apache OpenDAL PMC does not maintain, audit, endorse, provide user support, or handle security/CVE reports for this project. Apache OpenDAL, OpenDAL, and Apache are trademarks of the Apache Software Foundation.

`opendal-service-mongodb` provides a key-value storage backend backed by MongoDB for
applications built with Apache OpenDAL™.

## Compatibility

| Crate version | `opendal-core` version | Rust version |
| :--- | :--- | :--- |
| 0.60.0 | 0.60.0 | 1.95 |

## Use with `opendal-core`

Add the split crates directly:

```shell
cargo add opendal-core opendal-service-mongodb
```

Pass a configured service builder to `Operator::new`:

```rust,no_run
use opendal_core::{Operator, OperatorRegistry, Result};
use opendal_service_mongodb::{register_mongodb_service, Mongodb};

fn build_operator(builder: Mongodb) -> Result<Operator> {
    Operator::new(builder)
}

fn build_from_uri() -> Result<Operator> {
    register_mongodb_service(OperatorRegistry::get());
    Operator::from_uri("mongodb://mongo.internal:27017/analytics/events/session")
}
```

`register_mongodb_service(OperatorRegistry::get())` registers the `mongodb` scheme
for scheme-driven construction through `Operator::from_uri` and
`Operator::via_iter`. The URI path selects the database, collection, and optional
root, while the authority supplies the host and optional credentials. Special
characters in credentials and database names must be percent-encoded in the URI.
Direct construction through `Operator::new` does not require registration.

## Documentation

- [Rust API documentation](https://docs.rs/opendal-service-mongodb/0.60.0)
- [crates.io package](https://crates.io/crates/opendal-service-mongodb)

## License

Licensed under the Apache License, Version 2.0. See [LICENSE](https://github.com/opendal-contrib/opendal-service-mongodb/blob/main/LICENSE) and [NOTICE](https://github.com/opendal-contrib/opendal-service-mongodb/blob/main/NOTICE).
