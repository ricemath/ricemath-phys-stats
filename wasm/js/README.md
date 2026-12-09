# @ricemath/phys-stats

This package calculates physics counting statistics: discovery significance, p-values, CLs limits and Feldman-Cousins intervals.
The JavaScript wrapper computes nothing. Every number comes from the packaged `.wasm` file.

## Install

```sh
npm install @ricemath/phys-stats
```

Use Node 22 or later. The package is an ES module only. The package has no dependencies.

## Example (Node)

```js
import { load, PhysStatsError } from '@ricemath/phys-stats';

// With no argument, load() reads the phys-stats.wasm file of the package.
const stats = await load();
console.log(stats.f64.normalSf(3));
// 0.001349898031630093
console.log(stats.f64.asimovDiscoveryZ(10, 100));
// 0.9839916447569407
console.log(stats.f64.poissonPmf(10, 3.2));
// 0.0012647200634353668
try {
  stats.f64.asimovDiscoveryZ(10, 0);
} catch (error) {
  if (error instanceof PhysStatsError) console.log(error.code, error.input);
  // invalid_input b
}
```

## Example (browser)

With no argument, `load()` fetches `phys-stats.wasm` from the folder of `phys-stats.js`.
A bundler can move the `.wasm` file. In that case, fetch the file yourself and pass the bytes.
You can also pass a compiled `WebAssembly.Module`.

```js
import { load } from '@ricemath/phys-stats';

const bytes = await (await fetch(new URL('./phys-stats.wasm', location.href))).arrayBuffer();
const stats = await load(bytes);
console.log(stats.f64.normalCdf(1.3));
```

## Functions

`load()` returns an object with `version`, `exports`, `functionNames`, `f64` and `f32`.
Use `f32` for single precision. Each precision object has the members below.

| Member | What it returns |
|---|---|
| `asimovDiscoveryZ`, `asimovDiscoveryZUnc`, `asimovExclusionZ` | Asimov significance for a signal and a background |
| `normalSf`, `normalCdf`, `zFromP` | Normal survival function, distribution function and inverse |
| `pValueFromQ`, `pValueQTilde` | `{ p, z }` from a test statistic |
| `clsFromQ`, `expectedClsLimit` | CLs value and expected CLs limit |
| `grossVitellsPGlobal`, `trialsFactor`, `sidakPGlobal` | Global p-value and trials factor |
| `liMaZ`, `onoffProfileB`, `onoffQ` | On/off measurement significance and profile |
| `poissonPmf`, `poissonCdf`, `poissonSf` | Poisson mass, distribution and survival function |
| `clsValues`, `clsUpperLimit`, `clsExpectedLimits` | CLs for a count, upper limit, and expected limit band |
| `discoveryPValue`, `lrDiscoveryZ`, `discoveryCount` | Discovery p-value, likelihood-ratio significance and count |
| `fcAcceptance`, `fcInterval` | Feldman-Cousins acceptance range and interval |
| `upperLimit`, `lowerLimit`, `centralInterval` | Poisson upper limit, lower limit and central interval |
| `call(name, args)` | Raw result list of a function, by its C name |

## Errors

A failed call throws `PhysStatsError`.
It has `status` (the full status), `code` (the status kind name, for example `invalid_input`), `input` (the name of the input) and `reason`.
The code `bad_call` (status 100) means an unknown function name, a wrong argument count or a bad integer.
A panic in the module is a `WebAssembly.RuntimeError`.

## Numbers and accuracy

All arguments and results are JavaScript numbers. Counts must be exact nonnegative integers.
The `f64` object computes in double precision. The `f32` object rounds inputs to single precision, computes in single precision, and widens results to JavaScript numbers.
Counts are at most 1,000,000 and Poisson means are at most 10,000,000.
The module gives the same result bits as the native build of the Rust crate.

## Documentation

The functions, the result fields and the status codes are in
[docs/wasm.md](https://github.com/ricemath/ricemath-phys-stats/blob/HEAD/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option. See `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
