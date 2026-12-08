# Contributing to cosmic-ext-applet-monitor

Thank you for your interest in contributing! This document describes the development workflow, code standards, and how to submit changes.

## Development Setup

### Toolchain

Rust stable (edition 2024, requires ≥ 1.85):

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup component add rustfmt clippy
```

### System Libraries

Debian/Ubuntu:

```sh
sudo apt install -y libxkbcommon-dev pkg-config libwayland-dev libinput-dev libudev-dev libseat-dev libgbm-dev libegl-dev
```

### Build & Test Loop

Using `just`:
```sh
just check                 # run checks (fmt, clippy, test)
just build-release         # build optimized binary
sudo just install          # install
killall cosmic-panel       # reload panel
```

Or manual:
```sh
cargo test                 # run unit tests
cargo build --release      # build optimized binary
# Then reinstall and reload:
# sudo install -Dm755 target/release/cosmic-ext-applet-monitor /usr/local/bin/cosmic-ext-applet-monitor
# killall cosmic-panel
```

## Code Standards

### Checks Before Commit

All contributions must pass:

```sh
just check               # or manually:
cargo fmt --check        # formatting (or `cargo fmt` to auto-fix)
cargo clippy --all-targets -- -D warnings
cargo test
```

### Code Style

- Single file: `src/main.rs` contains the entire applet.
- Small helpers: each non-trivial helper function has one test (see `fmt_rate_units`, `level_boundaries`, `fmt_gb_test`).

### Tests

Non-trivial helpers must have at least one test. Example:

```rust
#[cfg(test)]
#[test]
fn my_function_behavior() {
    assert_eq!(my_function(input), expected_output);
}
```

Trivial one-liners (e.g., format strings) need no test.

## Commits

Use Conventional Commits:

```
feat: add per-interface network stats
fix: prevent panic when temp sensors are unavailable
docs: update USAGE with new thresholds
```

## Documentation

Every code change must update the relevant docs **in the same commit**:

1. **README.md** — brief overview (features, install)
2. **docs/USAGE.md** — user-visible behavior (metrics, thresholds, troubleshooting)
3. **docs/ARCHITECTURE.md** — internal structure, functions, data flow
4. **CHANGELOG.md** — add entry under `[Unreleased]`

If you skip docs, the PR will be asked to add them.

## Pull Request Flow

1. Fork or create a branch from `main`.
2. Make changes in a single commit (or logical sequence).
3. Ensure `cargo fmt --check`, `cargo clippy -- -D warnings`, and `cargo test` all pass.
4. Update docs + CHANGELOG.
5. Push and open a PR with a clear title and description.
6. For UI changes, include a screenshot.

## Reporting Bugs

Include:

- Steps to reproduce
- Expected vs. actual behavior
- System info: COSMIC version, Pop!_OS version, Rust version
- Debug output: `RUST_LOG=debug cosmic-ext-applet-monitor` (run outside panel)

## Packaging

- **Debian**: `cargo-deb` (run via release workflow; for local testing: `cargo deb --no-build` after `cargo build --release --locked`)
- **AUR**: `packaging/aur/PKGBUILD` (untested; maintainers update sha256sums)

## Questions?

Open an issue or contact the maintainer via GitHub (@mhdramadhanarvin).
