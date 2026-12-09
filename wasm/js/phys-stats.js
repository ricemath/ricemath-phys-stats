// JavaScript wrapper for the physics counting statistics WebAssembly module.
// The wrapper computes nothing: every number comes from the module.

/** Status codes of the module: the C kinds and the transport code. */
export const STATUS = Object.freeze({
  OK: 0,
  BAD_CALL: 100,
});

/** Error thrown for a failed call. */
export class PhysStatsError extends Error {
  /**
   * @param {number} status Full status returned by the call.
   * @param {string} code Status kind name from the module.
   * @param {string} input Name of the offending input (detail field).
   * @param {string} reason Reason text of the detail record.
   */
  constructor(status, code, input, reason) {
    super(`${code}: ${input}: ${reason}`);
    this.name = 'PhysStatsError';
    this.status = status;
    this.code = code;
    this.input = input;
    this.reason = reason;
  }
}

/**
 * Member table: [member, function name, argument names, result field names or null].
 * A null result list means one number.
 * @type {ReadonlyArray<readonly [string, string, readonly string[], readonly string[] | null]>}
 */
const TABLE = [
  ['asimovDiscoveryZ', 'asimov_discovery_z', ['s', 'b'], null],
  ['asimovDiscoveryZUnc', 'asimov_discovery_z_unc', ['s', 'b', 'sigmaB'], null],
  ['asimovExclusionZ', 'asimov_exclusion_z', ['s', 'b'], null],
  ['normalSf', 'normal_sf', ['z'], null],
  ['normalCdf', 'normal_cdf', ['z'], null],
  ['zFromP', 'z_from_p', ['p'], null],
  ['pValueFromQ', 'p_value_from_q', ['q'], ['p', 'z']],
  ['pValueQTilde', 'p_value_q_tilde', ['q', 'muOverSigma'], ['p', 'z']],
  ['clsFromQ', 'cls_from_q', ['q', 'qAsimov'], null],
  ['expectedClsLimit', 'expected_cls_limit', ['sigma', 'cl', 'nSigma'], null],
  ['grossVitellsPGlobal', 'gross_vitells_p_global', ['q', 'nRef', 'qRef'], null],
  ['trialsFactor', 'trials_factor', ['q', 'nRef', 'qRef'], null],
  ['sidakPGlobal', 'sidak_p_global', ['pLocal', 'trials'], null],
  ['liMaZ', 'li_ma_z', ['nOn', 'nOff', 'alpha'], null],
  ['onoffProfileB', 'onoff_profile_b', ['nOn', 'nOff', 'tau', 's'], null],
  ['onoffQ', 'onoff_q', ['nOn', 'nOff', 'tau', 's'], null],
  ['poissonPmf', 'poisson_pmf', ['n', 'mu'], null],
  ['poissonCdf', 'poisson_cdf', ['n', 'mu'], null],
  ['poissonSf', 'poisson_sf', ['n', 'mu'], null],
  ['clsValues', 'cls_values', ['n', 's', 'b'], ['cls_sb', 'cls_b', 'cls']],
  ['clsUpperLimit', 'cls_upper_limit', ['n', 'b', 'cl'], null],
  ['clsExpectedLimits', 'cls_expected_limits', ['b', 'cl'], ['minus_2', 'minus_1', 'median', 'plus_1', 'plus_2']],
  ['discoveryPValue', 'discovery_p_value', ['n', 'b'], ['p', 'z']],
  ['lrDiscoveryZ', 'lr_discovery_z', ['n', 'b'], null],
  ['discoveryCount', 'discovery_count', ['b', 'z'], null],
  ['fcAcceptance', 'fc_acceptance', ['mu', 'b', 'cl'], ['n_min', 'n_max']],
  ['fcInterval', 'fc_interval', ['n', 'b', 'cl', 'step', 'muMax'], ['mu_min', 'mu_max']],
  ['upperLimit', 'upper_limit', ['n', 'cl'], null],
  ['lowerLimit', 'lower_limit', ['n', 'cl'], null],
  ['centralInterval', 'central_interval', ['n', 'cl'], ['mu_min', 'mu_max']],
];

const decoder = new TextDecoder('utf-8');

/**
 * Read a zero-terminated UTF-8 string from linear memory.
 * @param {WebAssembly.Memory} memory
 * @param {number} address
 * @param {number} max
 * @returns {string}
 */
function cString(memory, address, max = 4096) {
  const bytes = new Uint8Array(memory.buffer, address, Math.min(max, memory.buffer.byteLength - address));
  const end = bytes.indexOf(0);
  return decoder.decode(end < 0 ? bytes : bytes.subarray(0, end));
}

/**
 * Build one precision object over a module instance.
 * @param {Record<string, any>} ex Module exports.
 * @param {string[]} names Function names; the index is the function number.
 * @param {string} callName Export that runs the call.
 */
function makePrecision(ex, names, callName) {
  const memory = ex.memory;
  /** @param {number} status */
  const fail = (status) => {
    // Views are made after every export call: the memory can grow.
    const detail = ex.rm_physstats_wasm_error_ptr();
    const field = cString(memory, detail + 48, 32);
    const reason = cString(memory, detail + 80, 128);
    const code = cString(memory, ex.rm_physstats_wasm_status_name(status));
    return new PhysStatsError(status, code, field, reason);
  };
  /**
   * @param {string} name
   * @param {ArrayLike<number>} args
   * @returns {number[]}
   */
  const raw = (name, args) => {
    const number = names.indexOf(name);
    if (number < 0) {
      // Unknown name: no call is made.
      throw new PhysStatsError(STATUS.BAD_CALL, 'bad_call', '', `unknown function name: ${String(name)}`);
    }
    const address = ex.rm_physstats_wasm_args(args.length);
    if (address === 0 && args.length > 0) {
      const detail = ex.rm_physstats_wasm_error_ptr();
      throw fail(new DataView(memory.buffer).getInt32(detail, true));
    }
    if (args.length > 0) new Float64Array(memory.buffer, address, args.length).set(Array.from(args));
    const status = ex[callName](number);
    if (status !== 0) throw fail(status);
    const length = ex.rm_physstats_wasm_result_len();
    if (length === 0) return [];
    return Array.from(new Float64Array(memory.buffer, ex.rm_physstats_wasm_result_ptr(), length));
  };
  /** @type {Record<string, any>} */
  const precision = {
    /**
     * @param {string} name
     * @param {ArrayLike<number>} args
     */
    call(name, args) {
      return raw(name, args);
    },
  };
  for (const [member, fn, , fields] of TABLE) {
    /** @param {...number} values */
    precision[member] = (...values) => {
      // A wrong argument count is judged by the module (status 100).
      const out = raw(fn, values);
      if (fields === null) return out[0];
      return Object.freeze(Object.fromEntries(fields.map((f, i) => [f, out[i]])));
    };
  }
  return Object.freeze(precision);
}

/** File name of the module packaged next to this file (written by wasm/build-npm.sh). */
const WASM_FILE = 'phys-stats.wasm';

/**
 * Read the packaged module: node:fs in Node (file: URL), fetch in a browser.
 * @returns {Promise<ArrayBuffer | ArrayBufferView>}
 */
async function packagedBytes() {
  const url = new URL(WASM_FILE, import.meta.url);
  if (url.protocol === 'file:') {
    // The specifiers are variables so the browser type check needs no Node types.
    const fsName = 'node:fs/promises';
    const urlName = 'node:url';
    const [fs, nodeUrl] = await Promise.all([import(fsName), import(urlName)]);
    return fs.readFile(nodeUrl.fileURLToPath(url));
  }
  const response = await fetch(url);
  if (!response.ok) throw new Error(`cannot fetch ${url.href}: HTTP ${response.status}`);
  return response.arrayBuffer();
}

/**
 * Load the module. With no argument, load the .wasm file packaged next to this file.
 * @param {ArrayBuffer | ArrayBufferView | WebAssembly.Module} [source]
 */
export async function load(source) {
  if (source === undefined) source = await packagedBytes();
  /** @type {WebAssembly.Instance} */
  let instance;
  if (source instanceof WebAssembly.Module) {
    instance = await WebAssembly.instantiate(source, {});
  } else {
    instance = (await WebAssembly.instantiate(/** @type {BufferSource} */ (source), {})).instance;
  }
  const ex = /** @type {Record<string, any>} */ (instance.exports);
  const memory = ex.memory;
  const count = ex.rm_physstats_wasm_function_count();
  /** @type {string[]} */
  const names = [];
  for (let i = 0; i < count; i += 1) {
    names.push(cString(memory, ex.rm_physstats_wasm_function_name(i)));
  }
  return Object.freeze({
    version: cString(memory, ex.rm_physstats_wasm_version()),
    exports: ex,
    functionNames: Object.freeze(names),
    f64: makePrecision(ex, names, 'rm_physstats_wasm_call'),
    f32: makePrecision(ex, names, 'rm_physstats_wasm_call_f32'),
  });
}
