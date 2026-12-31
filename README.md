# Apache OpenDAL™ Cacache Service

[![CI](https://github.com/opendal-contrib/opendal-service-cacache/actions/workflows/ci.yml/badge.svg)](https://github.com/opendal-contrib/opendal-service-cacache/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/License-Apache_2.0-blue.svg)](https://github.com/opendal-contrib/opendal-service-cacache/blob/main/LICENSE)

> **Note:** This project is maintained by the Apache OpenDAL™ PMC as a community-supported out-of-tree component under `opendal-contrib`. It is developed and released independently outside the Apache Software Foundation (ASF) release process. Apache OpenDAL, OpenDAL, and Apache are trademarks of the Apache Software Foundation.

`opendal-service-cacache` provides a content-addressable cache backend powered by
`cacache` for applications built with Apache OpenDAL™.


## Use with `opendal-core`

Add the split crates directly:

```shell
cargo add opendal-core opendal-service-cacache
```

Pass a configured service builder to `Operator::new`:

```rust
use opendal_core::{Operator, OperatorRegistry, Result};
use opendal_service_cacache::{register_cacache_service, Cacache};

fn build_operator(builder: Cacache) -> Result<Operator> {
    Operator::new(builder)
}

fn register_for_uri() {
    register_cacache_service(OperatorRegistry::get());
}
```

`register_for_uri` is only needed for scheme-driven construction through
`Operator::from_uri` or `Operator::via_iter`.

Services that send HTTP requests also require an HTTP transport in
`OperationContext`. See the
[`opendal-core` composition example](https://crates.io/crates/opendal-core).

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

- [Service configuration and examples](https://opendal.apache.org/services/cacache)
- [Rust API documentation](https://docs.rs/opendal-service-cacache)
- [Apache OpenDAL documentation](https://opendal.apache.org/docs/)

## License

Licensed under the Apache License, Version 2.0. See [LICENSE](https://github.com/opendal-contrib/opendal-service-cacache/blob/main/LICENSE) and [NOTICE](https://github.com/opendal-contrib/opendal-service-cacache/blob/main/NOTICE).
