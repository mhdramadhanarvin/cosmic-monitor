name := 'cosmic-ext-applet-monitor'
appid := 'dev.zanemy.CosmicMonitor'
rootdir := ''
prefix := '/usr/local'
bin-src := 'target/release'
bin-dst := rootdir + prefix / 'bin' / name
desktop-dst := rootdir + prefix / 'share/applications' / appid + '.desktop'

default: build-release

build-release *args:
    cargo build --release {{args}}

check:
    cargo fmt --check
    cargo clippy --all-targets -- -D warnings
    cargo test

install:
    install -Dm0755 {{bin-src}}/{{name}} {{bin-dst}}
    install -Dm0644 res/{{appid}}.desktop {{desktop-dst}}

uninstall:
    rm -f {{bin-dst}} {{desktop-dst}}
