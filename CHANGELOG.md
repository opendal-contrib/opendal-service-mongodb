# Changelog

All notable changes to `opendal-service-mongodb` and `opendal-service-gridfs` are documented in this file.

## [Unreleased]

### Documentation

- Documented standalone `opendal-core` 0.60 compatibility, Rust 1.95 MSRV, and URI registration for both crates.
- Clarified percent-encoding requirements for credentials and database names in MongoDB and GridFS URIs.

### Testing

- Added MongoDB and GridFS live test coverage for no-auth and basic-auth deployments.
