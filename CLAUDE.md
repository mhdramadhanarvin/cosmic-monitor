# cosmic-ext-applet-monitor

COSMIC panel applet (Rust, libcosmic + sysinfo) showing real-time CPU %, Memory %, Disk %, Temperature, and Network rates in the panel with clickable detail popup. Single file: `src/main.rs`. See `README.md` for details.

## Model rule

Execute every user task or request with the fast small model: delegate the actual work (exploration, edits, builds) to an Agent with `model: "haiku"`. The main session only plans, reviews the agent's result, and reports back.

## Commands

```sh
just check            # fmt --check, clippy -D warnings, test
just build-release
sudo just install     # binary + desktop file into /usr/local
killall cosmic-panel  # reload applet after reinstall
```

`sudo` and `killall cosmic-panel` are run by the user, not Claude.

## Docs Rule

Every code change must update relevant documentation in the same commit:

1. **README.md** — brief overview only (features, install, links to detailed docs)
2. **docs/USAGE.md** — user-visible behavior (metrics, thresholds, troubleshooting)
3. **docs/ARCHITECTURE.md** — internal structure, functions, data flow, extension steps
4. **CHANGELOG.md** — add entry under `[Unreleased]`

This ensures docs stay accurate as the code evolves. Skipping docs means the PR will be asked to add them.
