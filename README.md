# csgt-crud

Declarative CRUD screens for CSGT apps: listing, filters, forms and validation on Laravel for Rust.

Port of [`csgt/crud`](https://github.com/csgt/crud) `v8.0.32` to [Laravel for Rust](https://laravel.com/rust). It works on its own and composes with the other `csgt-*` packages.

## Installation

```toml
[dependencies]
csgt-crud = { git = "https://github.com/softlogic-gt/crud-rust", tag = "v0.3.0" }
```

## Usage

See [docs/](docs/README.md). Coming from the PHP package? [docs/parity.md](docs/parity.md) maps every PHP feature to its Rust counterpart.

## Development

See [AGENTS.md](AGENTS.md). It is written for coding agents and is the shortest complete guide for people too.
