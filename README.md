# RustWire ⚡

**Write Rust. Render HTML. Make it reactive.**

![Status](https://img.shields.io/badge/status-experimental%20alpha-orange) ![License](https://img.shields.io/badge/license-MIT-blue) [![CI](https://github.com/shm379/RustWire/actions/workflows/ci.yml/badge.svg)](https://github.com/shm379/RustWire/actions/workflows/ci.yml)

RustWire is an open-source experiment in **HTML-first, server-driven reactive interfaces for Rust**, inspired by the traditional Livewire programming model. Build interactive components with Rust and ordinary HTML, without requiring React, Vue, Inertia, or PHP.

> Early alpha: this is a standalone Axum proof of concept, not a production-ready framework or an official Laravel/Livewire project. Laravel Rust integration is planned.

## Why RustWire?

- Keep business logic, validation and component state on the server.
- Describe interactions declaratively using familiar `wire:*` attributes.
- Ship a small browser runtime instead of a mandatory frontend framework.
- Explore a migration path for existing Laravel/Livewire applications.

## Quick start

Requires stable Rust. Node.js 22+ is only needed for JS tests.

```bash
git clone https://github.com/shm379/RustWire.git
cd RustWire
cargo run --example counter
```

Open **http://127.0.0.1:3000** for the local counter demo.

## A familiar programming model

```rust
use nabux_rustwire::{Component, router};
use serde_json::Value;

#[derive(Default, Clone)]
struct Counter { count: i64 }

impl Component for Counter {
    fn render(&self) -> String {
        format!(r#"<p>{}</p><button wire:click="increment">+</button>"#, self.count)
    }

    fn action(&mut self, name: &str, _: Value) -> Result<(), String> {
        match name {
            "increment" => { self.count = self.count.saturating_add(1); Ok(()) }
            _ => Err("Unknown action".into()),
        }
    }
}
```

```html
<input wire:model.live="name">
<button wire:click="save">Save</button>
<p wire:loading hidden>Working…</p>
```

The application must implement the corresponding actions and model handlers. See [the complete counter example](examples/counter.rs).

## Architecture

```mermaid
flowchart LR
    A[HTML + browser runtime] -->|Action and model updates| B[Axum endpoint]
    B --> C[Rust component]
    C --> D[Server-side state]
    C -->|Rendered HTML + revision| A
```

## What's implemented?

| Capability | Alpha status |
|---|---|
| Rust Component trait | Implemented |
| wire:click / wire:submit | Implemented |
| wire:model / wire:model.live | Implemented |
| wire:loading | Implemented |
| Server-side state / capability token / revision | Implemented, experimental |
| Client request queue and focus restoration | Implemented |
| Keyed DOM morphing / Alpine.js | Planned |
| Laravel Rust adapter | Planned |
| Signed snapshots / Redis / tenant isolation | Planned |
| SPA navigation / WebSocket / streaming | Planned |
| RustBlade / RustVolt / migration tools | Planned |

The current runtime replaces the component subtree rather than performing true DOM morphing.

## Development

```bash
cargo test --all-targets
cargo check --all-targets
npm test
node --check web/runtime.js
```

The three JavaScript unit tests passed in the development environment. Rust compilation and browser integration have not yet been independently verified there; consult CI for the current results.

## Security & limitations

This is a **local development prototype**. Do not expose the example to the public internet. Instance tokens are bearer capabilities, not authenticated identities or signed snapshots. Before production, implement owner/tenant authorization, CSRF/origin checks, rate limiting, audit logging, distributed state and domain-level transactions/idempotency. Always escape untrusted text with `escape_html`. Templates must be trusted code. The single-process mutex store is not suitable for slow I/O or high throughput.

## Roadmap

1. Rust CI, browser end-to-end tests and keyed DOM morphing.
2. Authenticated component registry, signed snapshots, replay protection and Redis.
3. RustBlade templates, RustVolt components, Alpine integration and navigation.
4. Laravel Rust adapter, while retaining standalone Axum support.
5. Isolated NabuCRM Tasks pilot, parity tests and performance benchmarks.

## Contributing

Feedback, issues and pull requests are welcome. Please include a reproduction or test where possible. No performance advantage over Livewire or other frameworks has been established yet.

## License

MIT. Independent project by NabuxAI. Not affiliated with Laravel or Livewire. Original proof of concept, not a fork of the existing laravel-rustwire package. Package names are provisional; no crates.io or npm release is claimed.
