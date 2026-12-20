# wasm-sepia-image

Sepia filter for BMP images, running in the browser. The pixel loop is Rust compiled to WebAssembly.

![demo](screenshot.png)

## How it works

`transform` in `src/lib.rs` takes the raw bytes of a 24-bit uncompressed BMP. It reads width, height and pixel offset from the 54-byte header, then overwrites each pixel with the sepia matrix. JS passes a `Uint8Array` from the file input and shows the returned bytes as a Blob.

BMP because it's uncompressed, so there's no decoding to do, and browsers also render it.

## Setup

Needs Rust and `wasm-pack`:

```bash
cargo install wasm-pack
```

## Run

```bash
wasm-pack build --target web --out-dir web/pkg
cd web
python3 -m http.server 8080   # or: npx serve -s
```

Open the localhost URL, pick a `.bmp` (there's an `image.bmp` in the repo root), click **Apply Sepia**.

Needs a server. ES modules and WASM don't load over `file://`.

## Files

```
src/lib.rs    sepia transform
web/index.js  loads the WASM, handles the file input
web/index.html
web/pkg/      wasm-pack output, generated
image.bmp     sample input
```
