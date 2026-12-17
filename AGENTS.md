# csgt-crud

Declarative CRUD screens for CSGT apps: listing, filters, forms and validation on Laravel for Rust. It ports [`csgt/crud`](https://github.com/csgt/crud) at tag `v8.0.32`.

## Commands

- Test: `cargo test`
- Lint: `cargo clippy --all-targets -- -D warnings`
- Format: `cargo fmt`
- Coverage: `cargo llvm-cov --fail-under-lines 80`
- Dependency audit: `cargo deny check`
- Regenerate parity fixtures from the PHP package (needs Docker): `parity/run.sh`

## How work is done here

1. **Test first.** Write a failing test before any production code, then the smallest change that passes it, then refactor with the tests green. Never weaken or delete a test to make it pass.
2. **Parity with PHP.** When a behaviour is observable (rendered HTML, JSON, XML, a formatted string), the expected value comes from the PHP package, not from memory: add a case in `parity/cases/`, run `parity/run.sh`, commit the fixture, and assert against it with `tests/common::fixture`. Fixtures are frozen at `v8.0.32`; do not edit them by hand.
3. **Track it.** Every PHP feature has a row in [docs/parity.md](docs/parity.md). Update its status in the same change that implements it.
4. **Document in the same change.** Public API changes update `docs/`, the consumer skill in `.agents/skills/using-csgt-crud/SKILL.md` and `CHANGELOG.md`. Decisions that are hard to reverse get an ADR in `docs/decisions/` (copy `TEMPLATE.md`).

## Conventions

- Code, comments, docs and commit messages are in English. PHP names that were Spanish get English names; the mapping lives in `docs/parity.md`.
- Check the installed framework docs before using a `laravel-rust` API; never guess it from Laravel PHP. They ship with the crate: `$(cargo metadata --format-version 1 | jq -r '.packages[] | select(.name=="laravel-rust") | .manifest_path' | xargs dirname)/docs/`.
- Write direct, idiomatic Rust: clear domain names, short functions, no speculative abstractions. Comments only for a non-obvious *why*.
- Keep the crate usable on its own. Integration with another `csgt-*` package goes behind a Cargo feature, and the trait it needs is defined by the package that consumes it.
- Do not add dependencies without a reason recorded in the change description.
