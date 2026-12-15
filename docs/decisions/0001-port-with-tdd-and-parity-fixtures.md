# 0001. Port the PHP package with TDD against frozen parity fixtures

- Status: accepted
- Date: 2026-12-15

## Context

This crate replaces `csgt/crud` (`v8.0.32`, the newest tag when the port started). Applications already depend on its exact output and data, and the PHP package has few or no tests.

## Decision

- Every behaviour is written test first.
- Observable output is compared with fixtures produced by running the PHP package itself (`parity/run.sh`, Docker), frozen at `v8.0.32` and committed.
- `docs/parity.md` lists every PHP feature and its status.
- The crate version follows the `laravel-rust` minor it supports (`0.3.x`).

## Consequences

- Behaviour changes against PHP are deliberate and visible in a test diff.
- CI does not need PHP; regenerating fixtures does.
- Changes made upstream after `v8.0.32` are ported on purpose, by bumping the tag and regenerating fixtures.
