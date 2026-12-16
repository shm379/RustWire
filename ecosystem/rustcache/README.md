# RustCache

Bounded TTL cache with explicit deterministic clock.

## Alpha scope

Local cache abstraction; Redis, eviction policies and concurrency adapters are planned.

## Local tests

```bash
cargo test --manifest-path Cargo.toml
```

See `src/lib.rs` for the public API and usage examples in unit tests. This is an experimental building block, not a production-ready framework. Names and package identifiers are provisional. MIT licensed.
