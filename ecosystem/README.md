# Rust Ecosystem Lab

Ten independent, MIT-licensed alpha crates for common server-side web development tasks, inspired by familiar Laravel concepts. Working names are provisional and package availability has not been checked. These are standalone prototypes, not official Laravel packages or production replacements.

| Project | Scope |
|---|---|
| [RustBlade](rustblade) | Escaped HTML template rendering, inspired by Blade. |
| [RustValidate](rustvalidate) | Composable validation rules for Rust forms. |
| [RustPulse](rustpulse) | In-process typed event dispatch. |
| [RustQueue](rustqueue) | In-memory job queue with bounded retries and dead letters. |
| [RustFlow](rustflow) | Explicit workflow transition engine. |
| [RustSchedule](rustschedule) | Deterministic interval scheduling primitives. |
| [RustGate](rustgate) | Default-deny role and tenant policy primitives. |
| [RustScout](rustscout) | Small deterministic in-memory text search index. |
| [RustScope](rustscope) | Bounded local request telemetry and latency summaries. |
| [RustCache](rustcache) | Bounded TTL cache with explicit deterministic clock. |

## Test

```bash
cd ecosystem
cargo test --workspace
```

Every crate has unit tests and no external dependencies. The code is intentionally minimal. Each directory can be split into an independent repository later. See individual README files for scope and limitations. GitHub CI is the source of verification; no production readiness or performance claim is made.
