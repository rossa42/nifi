# nifi-rs

An independent Rust workspace for a future migration of Apache NiFi from Java.

**Current status.** The workspace builds, and the CLI prints the project version
and exits. The four Rust libraries currently contain documentation describing
their intended roles.

## Java reference

The reference contains the Apache NiFi 2.13.0 core, public API 2.16.0, and
upstream tests for the selected modules. [Legacy sources and provenance](legacy/README.md)

The migration map links Java contracts, implementations, and test cases that
can be used to compare behavior. [Migration map](legacy/migration-map.md)

## Build and run

Install [rustup](https://rust-lang.org/tools/install/), then run these commands
from the repository root.

```sh
cargo build --workspace --locked
cargo run --locked -p nifi-cli
```

The executable prints two lines.

```text
nifi-rs 0.1.0
Project setup in progress. Flow execution is pending.
```

The build requires the Rust tools and a system linker. The toolchain file
selects stable Rust, rustfmt, and Clippy. [Toolchain configuration](rust-toolchain.toml)

## Workspace layout

| Package | Intended responsibility |
| --- | --- |
| [nifi-core](crates/nifi-core/) | FlowFile model and shared contracts for processors, sessions, and storage. |
| [nifi-runtime](crates/nifi-runtime/) | Scheduling, queues, back pressure, and session coordination. |
| [nifi-processors](crates/nifi-processors/) | Processor implementations and their tests. |
| [nifi-repositories](crates/nifi-repositories/) | Persistence for FlowFile state, content, and provenance events. |
| [nifi-cli](crates/nifi-cli/) | Entry point for the `nifi-rs` executable and future integration of its components. |

The proposed design has the runtime, processors, and repositories depend on
contracts from `nifi-core`. The CLI would select the concrete implementations.

## Checks

GitHub Actions runs the same checks available locally. [CI workflow](.github/workflows/ci.yml)

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

The startup test verifies that the executable exits successfully and prints
the version declared in Cargo. [Startup test](crates/nifi-cli/tests/startup.rs)

## Migration planning

The plan lists open decisions and provides a template for comparing a flow
against Apache NiFi 2.13.0. [Migration plan](docs/migration-plan.md)

## License

The Rust workspace is licensed under the Apache License, Version 2.0. The
imported Apache NiFi sources in `legacy/` retain their upstream licenses and
notices; see [legacy provenance and licenses](legacy/README.md).
