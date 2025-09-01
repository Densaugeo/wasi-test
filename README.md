# WASI

## General Notes

A lot of common .wasm tools like wasm2wat and wasm-objdump are part of wabt. None of them support WASI. Instead, use the `wasm-tools` package on cargo.
- `wasm-tools [.wasm file] print` - Prints out WAT
- `wasm-tools [.wasm file] objdump` - Prints out module + component metadata
- `wasm-tools component wit [.wasm file]` - Prints out WIT

Used `wasm-tools` installed via Cargo. I also used a binary download of wasmtime 30.0.2. I'm not sure where I got it from but it might have come from https://github.com/bytecodealliance/wasmtime/releases .

Found a project called `pluginlab` that demonstrates running WASI modules in a shell https://github.com/topheman/webassembly-component-model-experiments . Plugin lab seems to have a way to run them in the browser too, using `jco` https://github.com/bytecodealliance/jco .
