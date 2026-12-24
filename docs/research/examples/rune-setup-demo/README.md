# rune-setup-demo

Helper files referenced by `../rune-setup-headless.md`. All verified in probes under `/mnt/sdcard/Download/rune-probe/`.

- `Cargo.toml.git-pin` — minimal downstream manifest pinning `anomalyco/rune` at `fe9b5cfd5409a32d66958d3ecad4645197ae2c75` (copy to `<app>/Cargo.toml`).
- `cargo-config/config.toml` — copy to `<app>/.cargo/config.toml`; enables `git-fetch-with-cli` so git `insteadOf` mirror rewrites apply.
- `scripts/gh-proxy-git-config.sh` — one-time `git config --global` rewrite to `https://gh-proxy.com/https://github.com/`.
- `scripts/tap.json` — sample `--script` (taps the hello example's `switch` twice).
- `hello-main.rs` — verbatim `examples/hello/src/main.rs` (minimal app + its `Runtime::new` unit test).
- `headless_api.rs` — programmatic headless test (`App::headless_runtime`, `click`, `KeyEvent`, `elements()`, `presented()`, `accessibility_json()`, `set_viewport`, `click_by_role`); copy to `<app>/tests/headless_api.rs`.

Typical run (target dir MUST be on an exec filesystem, not `/mnt/sdcard`):

```sh
export RUSTUP_TOOLCHAIN=1.99.1           # or add rust-toolchain.toml with channel = "1.99.1"
export CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target
cargo build --offline                     # dev profile; headless CLI compiled in automatically
$CARGO_TARGET_DIR/debug/<app> --list-scenes
$CARGO_TARGET_DIR/debug/<app> --scene on --snap /tmp/out.png --size 320x200 --scale 1
$CARGO_TARGET_DIR/debug/<app> --tree /tmp/tree.json --scene on
$CARGO_TARGET_DIR/debug/<app> --script scripts/tap.json --frames 48 --every 12 --strip /tmp/strip.png
cargo test --offline
```
