
# wasm_dashboard

This is a visualization of the [`neurogas`](https://crates.io/crates/neurogas) crate. It shows how gas particles move through a two-dimensional space and how they interact with each other.

The visualization is built with `eframe` and `wgpu`. The code is written in Rust and compiled to WebAssembly. This is a web application that runs in the browser or natively on Linux.

## Building

```bash
cargo clean

trunk build
```
you might need to add the wasm target if you haven't already: 

```bash
rustup target add wasm32-unknown-unknown
```

To specify a predictable output directory when building for the web, run:
```bash
wasm-pack build --target web --out-dir pkg --release
```

for the native version, run:
```bash
cargo run --release
```


In the `Cargo.toml` file, you can uncomment the line with `neurogas = { path = "../neurogas" }` and comment out the line with `neurogas = {version="0.0.3"}` to use the local version of the crate. This is useful for development and testing.


## Running

Start the development server with:

```bash
trunk serve --release
```

The application will be available in your browser at the address reported by Trunk.

## Project Status

This project is experimental and may be subject to major changes or breaking changes at any time. It may not be stable.

The code is not optimized for performance yet. Performance optimization is planned for the future.
