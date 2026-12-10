# PontaIME

PontaIME is an independent, offline Vietnamese input method in development. The Rust workspace provides Vietnamese Unicode primitives, [orthographic analysis](docs/ORTHOGRAPHY.md), and a headless Telex/VNI composition engine. It is not a desktop IME and does not predict words or collect typed content.

## Try the Unicode CLI

```sh
cargo run --locked -p ponta-cli -- unicode nfc $'Ậ'
cargo run --locked -p ponta-cli -- unicode nfd 'Ậ'
```

`unicode <nfc|nfd> <text>` takes one UTF-8 argument and writes the result without appending a newline. Only supported Vietnamese vowel graphemes are normalized; `đ` and `Đ` are recognized but unchanged, and unsupported graphemes are preserved byte for byte. This is not a whole-text Unicode normalizer. Use synthetic strings only: command-line arguments may appear in shell history or process listings.

## Convert or replay synthetic input

```sh
cargo run --locked -p ponta-cli -- convert --method telex 'tieengs Vieetj'
cargo run --locked -p ponta-cli -- convert --method vni 'tie6ng1'
cargo run --locked -p ponta-cli -- replay --fixture tests/fixtures/golden/telex.json
```

`convert` uses the same core for both input methods, writes committed text before any passed boundary, and explicitly commits the last composition. Like `unicode`, it adds no trailing newline. `replay` executes the specified synthetic fixture and returns nonzero on a read, format, or expectation error. See [testing](docs/TESTING.md) for fixture contracts.

## Develop

The workspace pins Rust 1.98.1, including rustfmt and Clippy. No display server or native graphical dependencies are needed. Cargo may fetch dependencies for development; after `cargo fetch --locked`, the tests can run with `--locked --offline`.

```sh
rustc --version
cargo --version
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build --workspace --release --locked
```

See [status](docs/STATUS.md) for gate evidence, [engine contracts](docs/ENGINE_SPEC.md) for the logical state machine, and [testing](docs/TESTING.md) for coverage and fixture formats. The project license has not been assigned; the crates are marked non-publishable pending a maintainer decision.
