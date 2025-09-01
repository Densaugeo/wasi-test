import wasmtime

# Tried to run a wasi module with Pythons wasmtime library but it doesn't seem
# to be doable yet
store = wasmtime.Store()
#with open('wasi.wasm', 'rb') as f:
#    module = wasmtime.Module(store.engine, f.read())
#instance = wasmtime.Instance(store, module, [])

import wasmtime.loader
import wasi

print(wasi)
