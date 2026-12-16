# RustGate

Default-deny role and tenant policy primitives.

## Alpha scope

Policy checks only. Callers must supply authenticated and trusted identity and tenant context.

## Local tests

```bash
cargo test --manifest-path Cargo.toml
```

See `src/lib.rs` for the public API and usage examples in unit tests. This is an experimental building block, not a production-ready framework. Names and package identifiers are provisional. MIT licensed.
