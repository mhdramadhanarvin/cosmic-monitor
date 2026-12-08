# cosmic-monitor

COSMIC panel applet (Rust, libcosmic + sysinfo) showing real-time CPU %, Memory %, Disk %, Temperature, and Network rates in the panel with clickable detail popup. Single file: `src/main.rs`. See `README.md` for details.

## Model rule

Execute every user task or request with the fast small model: delegate the actual work (exploration, edits, builds) to an Agent with `model: "haiku"`. The main session only plans, reviews the agent's result, and reports back.

## Commands

```sh
cargo test
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo build --release
sudo install -Dm755 target/release/cosmic-monitor /usr/local/bin/cosmic-monitor
sudo install -Dm644 res/dev.zanemy.CosmicMonitor.desktop /usr/local/share/applications/dev.zanemy.CosmicMonitor.desktop
killall cosmic-panel   # reload applet after reinstall
```

`sudo` and `killall cosmic-panel` are run by the user, not Claude.

## Docs Rule

Every code change must update relevant documentation in the same commit:

1. **README.md** — brief overview only (features, install, links to detailed docs)
2. **docs/USAGE.md** — user-visible behavior (metrics, thresholds, troubleshooting)
3. **docs/ARCHITECTURE.md** — internal structure, functions, data flow, extension steps
4. **CHANGELOG.md** — add entry under `[Unreleased]`

This ensures docs stay accurate as the code evolves. Skipping docs means the PR will be asked to add them.
