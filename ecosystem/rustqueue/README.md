# RustQueue

In-memory job queue with bounded retries and dead letters.

## Alpha scope

Horizon-inspired queue primitives; persistence, workers and dashboard not yet implemented.

## Local tests

```bash
cargo test --manifest-path Cargo.toml
```

See `src/lib.rs` for the public API and usage examples in unit tests. This is an experimental building block, not a production-ready framework. Names and package identifiers are provisional. MIT licensed.
