# @ricemath/phys-stats

Physics counting statistics (discovery significance, p-values, CLs limits, Feldman-Cousins intervals)
as a WebAssembly module with a small JavaScript wrapper. The wrapper computes nothing: every number
comes from the module, which is built from the Rust crate `ricemath-phys-stats`.

## Install

```sh
npm install @ricemath/phys-stats
```

Node 22 or later. The package has no dependencies.

## Example (Node)

```js
import { load, PhysStatsError } from '@ricemath/phys-stats';

// With no argument, load() reads the phys-stats.wasm file of the package.
const stats = await load();
console.log('version', stats.version);
console.log('Asimov Z', stats.f64.asimovDiscoveryZ(10, 50));
try {
  stats.f64.asimovDiscoveryZ(10, -1);
} catch (e) {
  if (e instanceof PhysStatsError) console.log(e.code, e.input);
}
```

`load(bytes)` also accepts the module bytes (an `ArrayBuffer` or a typed array) or a compiled
`WebAssembly.Module`. In a browser, `load()` fetches `phys-stats.wasm` next to `phys-stats.js`.

## Documentation

The functions, the result fields and the status codes are in
[docs/wasm.md](https://github.com/ricemath/ricemath-phys-stats-rust/blob/main/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option. See `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
