# cosmic-monitor

COSMIC panel applet (Rust, libcosmic + sysinfo) showing `CPU %  Mem %  ↓rx ↑tx` in the panel. Single file: `src/main.rs`. See `README.md` for details.

## Model rule

Execute every user task or request with the fast small model: delegate the actual work (exploration, edits, builds) to an Agent with `model: "haiku"`. The main session only plans, reviews the agent's result, and reports back.

## Commands

```sh
cargo test
cargo build --release
sudo install -Dm755 target/release/cosmic-monitor /usr/local/bin/cosmic-monitor
sudo install -Dm644 res/dev.zanemy.CosmicMonitor.desktop /usr/local/share/applications/dev.zanemy.CosmicMonitor.desktop
killall cosmic-panel   # reload applet after reinstall
```

`sudo` and `killall cosmic-panel` are run by the user, not Claude.
