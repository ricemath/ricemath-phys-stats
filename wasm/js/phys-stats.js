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
  ['betaCdf', 'beta_cdf', ['x', 'a', 'b'], null],
  ['betaQuantile', 'beta_quantile', ['p', 'a', 'b'], null],
  ['fractionIntervalBayes', 'fraction_interval_bayes', ['k', 'n', 'cl', 'priorA', 'priorB'], ['low', 'high']],
  ['fractionMedianBayes', 'fraction_median_bayes', ['k', 'n', 'priorA', 'priorB'], null],
  ['fractionIntervalExact', 'fraction_interval_exact', ['k', 'n', 'cl'], ['low', 'high']],
  ['fractionIntervalWilson', 'fraction_interval_wilson', ['k', 'n', 'cl'], ['low', 'high']],
  ['onoffPBi', 'onoff_p_bi', ['nOn', 'nOff', 'tau'], null],
  ['onoffZBi', 'onoff_z_bi', ['nOn', 'nOff', 'tau'], null],
  ['fcGaussAcceptance', 'fc_gauss_acceptance', ['m', 'cl'], ['lower', 'upper']],
  ['fcGaussInterval', 'fc_gauss_interval', ['x', 'cl'], ['lower', 'upper']],
  ['fcGaussIntervalSigma', 'fc_gauss_interval_sigma', ['x', 'sigma', 'cl'], ['lower', 'upper']],
];

/**
 * Functions over lists: [member, function name, list names, result fields or null, plain arguments
 * that come before the lists]. They have no measured form.
 * @type {ReadonlyArray<readonly [string, string, readonly string[], readonly string[] | null, readonly string[]]>}
 */
const ARRAY_TABLE = [
  ['cash', 'cash', ['counts', 'model'], null, []],
  ['cstat', 'cstat', ['counts', 'model'], null, []],
  ['cstatExpected', 'cstat_expected', ['model'], ['mean', 'variance'], []],
  ['wstat', 'wstat', ['onCounts', 'offCounts', 'modelSignal'], null, ['tau']],
];

/** Names of the count arguments: they stay exact. */
const COUNT_ARGS = new Set(['k', 'n', 'nOn', 'nOff']);
/** Functions with an integer result: no measured form. */
const NO_MEASURED_FORM = new Set([
  'discovery_count', 'fc_acceptance', 'beta_cdf', 'beta_quantile', 'fraction_interval_bayes',
  'fraction_median_bayes', 'fraction_interval_exact', 'fraction_interval_wilson',
  'onoff_p_bi', 'onoff_z_bi', 'fc_gauss_acceptance', 'fc_gauss_interval', 'fc_gauss_interval_sigma',
]);

/**
 * A measured record or a RiceMath Uncertain object (a class instance named Uncertain).
 * @param {any} v
 */
function isRecordLike(v) {
  if (typeof v !== 'object' || v === null) return false;
  if (isPlainRecord(v)) return 'value' in v || 'stdDev' in v;
  return /Uncertain/.test(v.constructor?.name ?? '');
}

/** @param {any} v */
function isPlainRecord(v) {
  const proto = Object.getPrototypeOf(v);
  return proto === Object.prototype || proto === null;
}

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
 * @param {string} callUName Export that runs the call with measured inputs.
 */
function makePrecision(ex, names, callName, callUName) {
  const memory = ex.memory;
  /**
   * @param {number} status
   * @param {readonly string[]} [argNames]
   */
  const fail = (status, argNames = []) => {
    if ((status & 255) === 6) {
      // A bad deviation: the position of the input is in the high bits.
      return new PhysStatsError(status, 'bad_std_dev', argNames[(status >> 8) - 1] ?? '',
        'stdDev is negative, infinite or NaN');
    }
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
  /**
   * Measured call: counts stay numbers; each real input becomes a value and a deviation.
   * @param {string} member
   * @param {string} fn
   * @param {readonly string[]} argNames
   * @param {readonly string[] | null} fields
   * @param {ArrayLike<any>} values
   */
  const measured = (member, fn, argNames, fields, values) => {
    const number = names.indexOf(fn);
    if (NO_MEASURED_FORM.has(fn)) {
      throw new PhysStatsError(STATUS.BAD_CALL, 'bad_call', '',
        `${member} has an integer result and accepts no measured input`);
    }
    if (values.length !== argNames.length) {
      throw new PhysStatsError(STATUS.BAD_CALL, 'bad_call', '', 'wrong argument count');
    }
    /** @type {number[]} */
    const args = [];
    /** @type {string[]} */
    const realNames = [];
    argNames.forEach((name, i) => {
      const v = values[i];
      const isCount = COUNT_ARGS.has(name);
      if (isRecordLike(v)) {
        if (!isPlainRecord(v)) {
          throw new PhysStatsError(STATUS.BAD_CALL, 'bad_call', name,
            'a RiceMath Uncertain object is not accepted because its correlations would be lost; '
            + 'pass { value, stdDev } and combine the gradient with the covariance yourself');
        }
        if (isCount) {
          throw new PhysStatsError(STATUS.BAD_CALL, 'bad_call', name, 'a count has no stdDev');
        }
        if (typeof v.value !== 'number') {
          throw new PhysStatsError(STATUS.BAD_CALL, 'bad_call', name, 'value must be a number');
        }
        if (typeof v.stdDev !== 'number') {
          throw new PhysStatsError(STATUS.BAD_CALL, 'bad_call', name, 'stdDev must be a number');
        }
        args.push(v.value, v.stdDev);
      } else if (isCount) {
        args.push(Number(v));
      } else {
        args.push(Number(v), 0);
      }
      if (!isCount) realNames.push(name);
    });
    const address = ex.rm_physstats_wasm_args(args.length);
    new Float64Array(memory.buffer, address, args.length).set(args);
    const status = ex[callUName](number);
    if (status !== 0) throw fail(status, argNames);
    const length = ex.rm_physstats_wasm_result_len();
    const out = new Float64Array(memory.buffer, ex.rm_physstats_wasm_result_ptr(), length).slice();
    const stride = 3 + realNames.length;
    const labels = fields ?? [null];
    /** @type {Record<string, any>} */
    const result = {};
    /** @type {string[]} */
    const warnings = [];
    /** @type {Record<string, string>} */
    const unavailable = {};
    labels.forEach((label, o) => {
      const base = o * stride;
      const note = out[base + 2];
      if (note === -2) {
        const reason = cString(memory, ex.rm_physstats_wasm_reason_ptr(o), ex.rm_physstats_wasm_reason_len(o));
        unavailable[label ?? member] = reason;
        if (label !== null) result[label] = null;
        return;
      }
      const own = note >= 0 ? [`near_limit: ${realNames[note]}`] : [];
      for (const w of own) if (!warnings.includes(w)) warnings.push(w);
      const item = {
        value: out[base],
        stdDev: out[base + 1],
        gradient: Object.freeze(Array.from(out.subarray(base + 3, base + stride))),
        warnings: Object.freeze(own),
      };
      if (label === null) Object.assign(result, item);
      else result[label] = Object.freeze(item);
    });
    result.warnings = Object.freeze(warnings);
    result.unavailable = Object.freeze(unavailable);
    for (const w of warnings) console.warn(`${member}: ${w}`);
    return Object.freeze(result);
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
  for (const [member, fn, argNames, fields] of TABLE) {
    /** @param {...any} values */
    precision[member] = (...values) => {
      // Records are looked for only when the plain path meets a nonnumber.
      for (const v of values) {
        if (typeof v !== 'number' && isRecordLike(v)) return measured(member, fn, argNames, fields, values);
      }
      // A wrong argument count is judged by the module (status 100).
      const out = raw(fn, values);
      if (fields === null) return out[0];
      return Object.freeze(Object.fromEntries(fields.map((f, i) => [f, out[i]])));
    };
  }
  // The functions over lists of bins. The module takes one flat list of numbers (see call_array
  // in wasm/src/lib.rs); the wrapper joins the lists and checks the shape only.
  for (const [member, fn, listNames, fields, front] of ARRAY_TABLE) {
    /** @param {...any} values */
    precision[member] = (...values) => {
      /** @type {any[]} */
      const lists = values.slice(front.length);
      const head = values.slice(0, front.length);
      if (values.length !== front.length + listNames.length) {
        throw new PhysStatsError(STATUS.BAD_CALL, 'bad_call', '', 'wrong argument count');
      }
      lists.forEach((/** @type {any} */ list, /** @type {number} */ i) => {
        if (!Array.isArray(list) && !ArrayBuffer.isView(list)) {
          throw new PhysStatsError(STATUS.BAD_CALL, 'bad_call', listNames[i], 'must be an array of numbers');
        }
        if (/** @type {any} */ (list).length !== lists[0].length && fn !== 'cstat_expected') {
          throw new PhysStatsError(STATUS.BAD_CALL, 'bad_call', listNames[i], 'must have the same length as the other lists');
        }
      });
      const out = raw(fn, [...head, ...lists.flatMap((list) => Array.from(list))]);
      if (fields === null) return out[0];
      return Object.freeze(Object.fromEntries(fields.map((f, i) => [f, out[i]])));
    };
  }
  // The ratio functions take a method: 'exact', 'wilson' or { kind: 'bayes', priorA, priorB }.
  // The module takes eight numbers (see call_array in wasm/src/lib.rs).
  /**
   * @param {any} method
   * @returns {number[]} The method number and the two prior parameters.
   */
  const methodArgs = (method) => {
    if (method === 'exact') return [0, 0, 0];
    if (method === 'wilson') return [1, 0, 0];
    if (method !== null && typeof method === 'object' && method.kind === 'bayes') {
      return [2, Number(method.priorA), Number(method.priorB)];
    }
    throw new PhysStatsError(STATUS.BAD_CALL, 'bad_call', 'method',
      "must be 'exact', 'wilson' or { kind: 'bayes', priorA, priorB }");
  };
  /** @param {...any} values */
  precision.countRatioInterval = (...values) => {
    if (values.length !== 6) throw new PhysStatsError(STATUS.BAD_CALL, 'bad_call', '', 'wrong argument count');
    const [a, b, exposureA, exposureB, cl, method] = values;
    const out = raw('count_ratio_interval', [a, b, exposureA, exposureB, cl, ...methodArgs(method)]);
    // A limit that does not exist is null, never a number.
    return Object.freeze({ low: out[0], high: out[2] === 1 ? out[1] : null });
  };
  /** @param {...any} values */
  precision.hardnessRatioInterval = (...values) => {
    if (values.length !== 6) throw new PhysStatsError(STATUS.BAD_CALL, 'bad_call', '', 'wrong argument count');
    const [hard, soft, exposureHard, exposureSoft, cl, method] = values;
    const out = raw('hardness_ratio_interval', [hard, soft, exposureHard, exposureSoft, cl, ...methodArgs(method)]);
    return Object.freeze({ low: out[0], high: out[1] });
  };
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
    f64: makePrecision(ex, names, 'rm_physstats_wasm_call', 'rm_physstats_wasm_call_u'),
    f32: makePrecision(ex, names, 'rm_physstats_wasm_call_f32', 'rm_physstats_wasm_call_u_f32'),
  });
}
