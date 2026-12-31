# opendal-service-cacache

[![CI](https://github.com/opendal-contrib/opendal-service-cacache/actions/workflows/ci.yml/badge.svg)](https://github.com/opendal-contrib/opendal-service-cacache/actions/workflows/ci.yml)
[![Crates.io](https://img.shields.io/crates/v/opendal-service-cacache.svg)](https://crates.io/crates/opendal-service-cacache)
[![Docs.rs](https://docs.rs/opendal-service-cacache/badge.svg)](https://docs.rs/opendal-service-cacache)
[![License](https://img.shields.io/badge/License-Apache_2.0-blue.svg)](https://github.com/opendal-contrib/opendal-service-cacache/blob/main/LICENSE)

`opendal-service-cacache` is an independent, community-maintained Cacache service
backend for [Apache OpenDAL™](https://opendal.apache.org/). It is derived from the
Apache OpenDAL project and is independently developed and released outside the
Apache Software Foundation (ASF).

The Apache OpenDAL PMC does not maintain, audit, endorse, provide user support, or handle security/CVE reports for this project.

Apache OpenDAL, OpenDAL, and Apache are trademarks of the Apache Software
Foundation.

## Compatibility

| `opendal-service-cacache` | `opendal-core` |
| --- | --- |
| 0.60.0 | 0.60.0 |

## Use with `opendal-core`

Add the released crates:

```shell
cargo add opendal-core opendal-service-cacache
```

Pass a configured service builder to `Operator::new`:

```rust
use opendal_core::{Operator, Result};
use opendal_service_cacache::Cacache;

fn build_operator() -> Result<Operator> {
    let builder = Cacache::default().datadir("/tmp/opendal/cacache");
    Operator::new(builder)
}
```

### Construct from a URI

Register the `cacache` scheme with the process-wide `OperatorRegistry` before
using `Operator::from_uri` or `Operator::via_iter`:

```rust
use opendal_core::{Operator, OperatorRegistry, Result};
use opendal_service_cacache::register_cacache_service;

fn build_operator_from_uri() -> Result<Operator> {
    register_cacache_service(OperatorRegistry::get());
    Operator::from_uri("cacache:///tmp/opendal/cacache")
}
```

## Testing

The tests create a real `cacache` store in a unique temporary directory. To use
the sample configuration from `.env.example`, point
`OPENDAL_CACACHE_DATADIR` at a temporary directory and run the same command as
CI:

```shell
OPENDAL_CACACHE_DATADIR=/tmp/opendal/cacache/ cargo test
```

The datadir integration test creates a unique directory below
`OPENDAL_CACACHE_DATADIR`, checks the persisted `cacache` files, reopens the
operator, and removes only the directory it created. When the variable is not
set, the test uses an isolated temporary directory. Tests do not load `.env`
files automatically.

## Documentation

- [Rust API documentation](https://docs.rs/opendal-service-cacache)
- [Crate on crates.io](https://crates.io/crates/opendal-service-cacache)
- [`opendal-core` 0.60 API documentation](https://docs.rs/opendal-core/0.60.0/opendal_core/)

## License

Licensed under the Apache License, Version 2.0. See [LICENSE](https://github.com/opendal-contrib/opendal-service-cacache/blob/main/LICENSE) and [NOTICE](https://github.com/opendal-contrib/opendal-service-cacache/blob/main/NOTICE).
