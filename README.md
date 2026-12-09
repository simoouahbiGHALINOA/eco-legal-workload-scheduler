# eco-legal-workload-scheduler

A deterministic Rust planner for legal matter work, deadline-driven filings, and limited daily team capacity.

## What it does

- Orders ready work by earliest deadline, then higher priority, then stable ID.
- Assigns each work item to one day without exceeding daily capacity.
- Requires each dependency to be completed on an earlier day; previously completed dependencies can be supplied to the planning window.
- Keeps work items sharing an exclusive operational resource on separate days.
- Reports work that cannot be placed, with a reason (missed window, unscheduled dependency, oversized effort, or no conflict-free capacity).
- Validates identifiers, duplicate work, dependency references, effort, and planning-window bounds.

Days are integer day numbers in the caller's chosen calendar (for example, days since a fixed epoch). The scheduler does not infer a jurisdiction's court calendar or provide legal advice. `exclusive_resources` are operational scheduling constraints—not legal conflict-of-interest determinations. Use opaque matter references and do not put privileged/client content in identifiers.

## Run

```powershell
cargo run
```

## Validate

```powershell
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
cargo build --all-targets
```

## Documentation

- [Architecture](docs/architecture.md)
- [Project site](https://simoouahbighalinoa.github.io/eco-legal-workload-scheduler/)