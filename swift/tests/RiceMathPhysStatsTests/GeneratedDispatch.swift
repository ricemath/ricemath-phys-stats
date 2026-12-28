// DO NOT EDIT: written by tools/gen_swift.py from the C headers.
// Run `python3 tools/gen_swift.py` after a change of the C headers.

import RiceMathPhysStats

/// Call a plain function by its C name; nil when the name is unknown.
func dispatchPlain(_ name: String, single: Bool, _ a: [Double]) throws -> [Double]? {
    switch name {
    case "asimov_discovery_z":
        guard a.count == 2 else { throw arity(name, a.count) }
        if single {
            let r = try PhysStats.asimovDiscoveryZ(s: Float(a[0]), b: Float(a[1]))
            return [Double(r)]
        }
        let r = try PhysStats.asimovDiscoveryZ(s: a[0], b: a[1])
        return [Double(r)]
    case "asimov_discovery_z_unc":
        guard a.count == 3 else { throw arity(name, a.count) }
        if single {
            let r = try PhysStats.asimovDiscoveryZUnc(s: Float(a[0]), b: Float(a[1]), sigmaB: Float(a[2]))
            return [Double(r)]
        }
        let r = try PhysStats.asimovDiscoveryZUnc(s: a[0], b: a[1], sigmaB: a[2])
        return [Double(r)]
    case "asimov_exclusion_z":
        guard a.count == 2 else { throw arity(name, a.count) }
        if single {
            let r = try PhysStats.asimovExclusionZ(s: Float(a[0]), b: Float(a[1]))
            return [Double(r)]
        }
        let r = try PhysStats.asimovExclusionZ(s: a[0], b: a[1])
        return [Double(r)]
    case "normal_sf":
        guard a.count == 1 else { throw arity(name, a.count) }
        if single {
            let r = try PhysStats.normalSf(z: Float(a[0]))
            return [Double(r)]
        }
        let r = try PhysStats.normalSf(z: a[0])
        return [Double(r)]
    case "normal_cdf":
        guard a.count == 1 else { throw arity(name, a.count) }
        if single {
            let r = try PhysStats.normalCdf(z: Float(a[0]))
            return [Double(r)]
        }
        let r = try PhysStats.normalCdf(z: a[0])
        return [Double(r)]
    case "z_from_p":
        guard a.count == 1 else { throw arity(name, a.count) }
        if single {
            let r = try PhysStats.zFromP(p: Float(a[0]))
            return [Double(r)]
        }
        let r = try PhysStats.zFromP(p: a[0])
        return [Double(r)]
    case "p_value_from_q":
        guard a.count == 1 else { throw arity(name, a.count) }
        if single {
            let r = try PhysStats.pValueFromQ(q: Float(a[0]))
            return [Double(r.p), Double(r.z)]
        }
        let r = try PhysStats.pValueFromQ(q: a[0])
        return [Double(r.p), Double(r.z)]
    case "p_value_q_tilde":
        guard a.count == 2 else { throw arity(name, a.count) }
        if single {
            let r = try PhysStats.pValueQTilde(q: Float(a[0]), muOverSigma: Float(a[1]))
            return [Double(r.p), Double(r.z)]
        }
        let r = try PhysStats.pValueQTilde(q: a[0], muOverSigma: a[1])
        return [Double(r.p), Double(r.z)]
    case "cls_from_q":
        guard a.count == 2 else { throw arity(name, a.count) }
        if single {
            let r = try PhysStats.clsFromQ(q: Float(a[0]), qAsimov: Float(a[1]))
            return [Double(r)]
        }
        let r = try PhysStats.clsFromQ(q: a[0], qAsimov: a[1])
        return [Double(r)]
    case "expected_cls_limit":
        guard a.count == 3 else { throw arity(name, a.count) }
        if single {
            let r = try PhysStats.expectedClsLimit(sigma: Float(a[0]), cl: Float(a[1]), nSigma: Float(a[2]))
            return [Double(r)]
        }
        let r = try PhysStats.expectedClsLimit(sigma: a[0], cl: a[1], nSigma: a[2])
        return [Double(r)]
    case "gross_vitells_p_global":
        guard a.count == 3 else { throw arity(name, a.count) }
        if single {
            let r = try PhysStats.grossVitellsPGlobal(q: Float(a[0]), nRef: Float(a[1]), qRef: Float(a[2]))
            return [Double(r)]
        }
        let r = try PhysStats.grossVitellsPGlobal(q: a[0], nRef: a[1], qRef: a[2])
        return [Double(r)]
    case "trials_factor":
        guard a.count == 3 else { throw arity(name, a.count) }
        if single {
            let r = try PhysStats.trialsFactor(q: Float(a[0]), nRef: Float(a[1]), qRef: Float(a[2]))
            return [Double(r)]
        }
        let r = try PhysStats.trialsFactor(q: a[0], nRef: a[1], qRef: a[2])
        return [Double(r)]
    case "sidak_p_global":
        guard a.count == 2 else { throw arity(name, a.count) }
        if single {
            let r = try PhysStats.sidakPGlobal(pLocal: Float(a[0]), trials: Float(a[1]))
            return [Double(r)]
        }
        let r = try PhysStats.sidakPGlobal(pLocal: a[0], trials: a[1])
        return [Double(r)]
    case "li_ma_z":
        guard a.count == 3 else { throw arity(name, a.count) }
        if single {
            let r = try PhysStats.liMaZ(nOn: try count(a[0], "n_on"), nOff: try count(a[1], "n_off"), alpha: Float(a[2]))
            return [Double(r)]
        }
        let r = try PhysStats.liMaZ(nOn: try count(a[0], "n_on"), nOff: try count(a[1], "n_off"), alpha: a[2])
        return [Double(r)]
    case "onoff_profile_b":
        guard a.count == 4 else { throw arity(name, a.count) }
        if single {
            let r = try PhysStats.onoffProfileB(nOn: try count(a[0], "n_on"), nOff: try count(a[1], "n_off"), tau: Float(a[2]), s: Float(a[3]))
            return [Double(r)]
        }
        let r = try PhysStats.onoffProfileB(nOn: try count(a[0], "n_on"), nOff: try count(a[1], "n_off"), tau: a[2], s: a[3])
        return [Double(r)]
    case "onoff_q":
        guard a.count == 4 else { throw arity(name, a.count) }
        if single {
            let r = try PhysStats.onoffQ(nOn: try count(a[0], "n_on"), nOff: try count(a[1], "n_off"), tau: Float(a[2]), s: Float(a[3]))
            return [Double(r)]
        }
        let r = try PhysStats.onoffQ(nOn: try count(a[0], "n_on"), nOff: try count(a[1], "n_off"), tau: a[2], s: a[3])
        return [Double(r)]
    case "poisson_pmf":
        guard a.count == 2 else { throw arity(name, a.count) }
        if single {
            let r = try PhysStats.poissonPmf(n: try count(a[0], "n"), mu: Float(a[1]))
            return [Double(r)]
        }
        let r = try PhysStats.poissonPmf(n: try count(a[0], "n"), mu: a[1])
        return [Double(r)]
    case "poisson_cdf":
        guard a.count == 2 else { throw arity(name, a.count) }
        if single {
            let r = try PhysStats.poissonCdf(n: try count(a[0], "n"), mu: Float(a[1]))
            return [Double(r)]
        }
        let r = try PhysStats.poissonCdf(n: try count(a[0], "n"), mu: a[1])
        return [Double(r)]
    case "poisson_sf":
        guard a.count == 2 else { throw arity(name, a.count) }
        if single {
            let r = try PhysStats.poissonSf(n: try count(a[0], "n"), mu: Float(a[1]))
            return [Double(r)]
        }
        let r = try PhysStats.poissonSf(n: try count(a[0], "n"), mu: a[1])
        return [Double(r)]
    case "cls_values":
        guard a.count == 3 else { throw arity(name, a.count) }
        if single {
            let r = try PhysStats.clsValues(n: try count(a[0], "n"), s: Float(a[1]), b: Float(a[2]))
            return [Double(r.clsb), Double(r.clb), Double(r.cls)]
        }
        let r = try PhysStats.clsValues(n: try count(a[0], "n"), s: a[1], b: a[2])
        return [Double(r.clsb), Double(r.clb), Double(r.cls)]
    case "cls_upper_limit":
        guard a.count == 3 else { throw arity(name, a.count) }
        if single {
            let r = try PhysStats.clsUpperLimit(n: try count(a[0], "n"), b: Float(a[1]), cl: Float(a[2]))
            return [Double(r)]
        }
        let r = try PhysStats.clsUpperLimit(n: try count(a[0], "n"), b: a[1], cl: a[2])
        return [Double(r)]
    case "cls_expected_limits":
        guard a.count == 2 else { throw arity(name, a.count) }
        if single {
            let r = try PhysStats.clsExpectedLimits(b: Float(a[0]), cl: Float(a[1]))
            return [Double(r.minusTwoSigma), Double(r.minusOneSigma), Double(r.median), Double(r.plusOneSigma), Double(r.plusTwoSigma)]
        }
        let r = try PhysStats.clsExpectedLimits(b: a[0], cl: a[1])
        return [Double(r.minusTwoSigma), Double(r.minusOneSigma), Double(r.median), Double(r.plusOneSigma), Double(r.plusTwoSigma)]
    case "discovery_p_value":
        guard a.count == 2 else { throw arity(name, a.count) }
        if single {
            let r = try PhysStats.discoveryPValue(n: try count(a[0], "n"), b: Float(a[1]))
            return [Double(r.p), Double(r.z)]
        }
        let r = try PhysStats.discoveryPValue(n: try count(a[0], "n"), b: a[1])
        return [Double(r.p), Double(r.z)]
    case "lr_discovery_z":
        guard a.count == 2 else { throw arity(name, a.count) }
        if single {
            let r = try PhysStats.lrDiscoveryZ(n: try count(a[0], "n"), b: Float(a[1]))
            return [Double(r)]
        }
        let r = try PhysStats.lrDiscoveryZ(n: try count(a[0], "n"), b: a[1])
        return [Double(r)]
    case "discovery_count":
        guard a.count == 2 else { throw arity(name, a.count) }
        if single {
            let r = try PhysStats.discoveryCount(b: Float(a[0]), z: Float(a[1]))
            return [Double(r)]
        }
        let r = try PhysStats.discoveryCount(b: a[0], z: a[1])
        return [Double(r)]
    case "fc_acceptance":
        guard a.count == 3 else { throw arity(name, a.count) }
        if single {
            let r = try PhysStats.fcAcceptance(mu: Float(a[0]), b: Float(a[1]), cl: Float(a[2]))
            return [Double(r.lower), Double(r.upper)]
        }
        let r = try PhysStats.fcAcceptance(mu: a[0], b: a[1], cl: a[2])
        return [Double(r.lower), Double(r.upper)]
    case "fc_interval":
        guard a.count == 5 else { throw arity(name, a.count) }
        if single {
            let r = try PhysStats.fcInterval(n: try count(a[0], "n"), b: Float(a[1]), cl: Float(a[2]), step: Float(a[3]), muMax: Float(a[4]))
            return [Double(r.lower), Double(r.upper)]
        }
        let r = try PhysStats.fcInterval(n: try count(a[0], "n"), b: a[1], cl: a[2], step: a[3], muMax: a[4])
        return [Double(r.lower), Double(r.upper)]
    case "upper_limit":
        guard a.count == 2 else { throw arity(name, a.count) }
        if single {
            let r = try PhysStats.upperLimit(n: try count(a[0], "n"), cl: Float(a[1]))
            return [Double(r)]
        }
        let r = try PhysStats.upperLimit(n: try count(a[0], "n"), cl: a[1])
        return [Double(r)]
    case "lower_limit":
        guard a.count == 2 else { throw arity(name, a.count) }
        if single {
            let r = try PhysStats.lowerLimit(n: try count(a[0], "n"), cl: Float(a[1]))
            return [Double(r)]
        }
        let r = try PhysStats.lowerLimit(n: try count(a[0], "n"), cl: a[1])
        return [Double(r)]
    case "central_interval":
        guard a.count == 2 else { throw arity(name, a.count) }
        if single {
            let r = try PhysStats.centralInterval(n: try count(a[0], "n"), cl: Float(a[1]))
            return [Double(r.lower), Double(r.upper)]
        }
        let r = try PhysStats.centralInterval(n: try count(a[0], "n"), cl: a[1])
        return [Double(r.lower), Double(r.upper)]
    case "beta_cdf":
        guard a.count == 3 else { throw arity(name, a.count) }
        if single {
            let r = try PhysStats.betaCdf(x: Float(a[0]), a: Float(a[1]), b: Float(a[2]))
            return [Double(r)]
        }
        let r = try PhysStats.betaCdf(x: a[0], a: a[1], b: a[2])
        return [Double(r)]
    case "beta_quantile":
        guard a.count == 3 else { throw arity(name, a.count) }
        if single {
            let r = try PhysStats.betaQuantile(p: Float(a[0]), a: Float(a[1]), b: Float(a[2]))
            return [Double(r)]
        }
        let r = try PhysStats.betaQuantile(p: a[0], a: a[1], b: a[2])
        return [Double(r)]
    case "fraction_interval_bayes":
        guard a.count == 5 else { throw arity(name, a.count) }
        if single {
            let r = try PhysStats.fractionIntervalBayes(k: try count(a[0], "k"), n: try count(a[1], "n"), cl: Float(a[2]), priorA: Float(a[3]), priorB: Float(a[4]))
            return [Double(r.lower), Double(r.upper)]
        }
        let r = try PhysStats.fractionIntervalBayes(k: try count(a[0], "k"), n: try count(a[1], "n"), cl: a[2], priorA: a[3], priorB: a[4])
        return [Double(r.lower), Double(r.upper)]
    case "fraction_median_bayes":
        guard a.count == 4 else { throw arity(name, a.count) }
        if single {
            let r = try PhysStats.fractionMedianBayes(k: try count(a[0], "k"), n: try count(a[1], "n"), priorA: Float(a[2]), priorB: Float(a[3]))
            return [Double(r)]
        }
        let r = try PhysStats.fractionMedianBayes(k: try count(a[0], "k"), n: try count(a[1], "n"), priorA: a[2], priorB: a[3])
        return [Double(r)]
    case "fraction_interval_exact":
        guard a.count == 3 else { throw arity(name, a.count) }
        if single {
            let r = try PhysStats.fractionIntervalExact(k: try count(a[0], "k"), n: try count(a[1], "n"), cl: Float(a[2]))
            return [Double(r.lower), Double(r.upper)]
        }
        let r = try PhysStats.fractionIntervalExact(k: try count(a[0], "k"), n: try count(a[1], "n"), cl: a[2])
        return [Double(r.lower), Double(r.upper)]
    case "fraction_interval_wilson":
        guard a.count == 3 else { throw arity(name, a.count) }
        if single {
            let r = try PhysStats.fractionIntervalWilson(k: try count(a[0], "k"), n: try count(a[1], "n"), cl: Float(a[2]))
            return [Double(r.lower), Double(r.upper)]
        }
        let r = try PhysStats.fractionIntervalWilson(k: try count(a[0], "k"), n: try count(a[1], "n"), cl: a[2])
        return [Double(r.lower), Double(r.upper)]
    case "onoff_p_bi":
        guard a.count == 3 else { throw arity(name, a.count) }
        if single {
            let r = try PhysStats.onoffPBi(nOn: try count(a[0], "n_on"), nOff: try count(a[1], "n_off"), tau: Float(a[2]))
            return [Double(r)]
        }
        let r = try PhysStats.onoffPBi(nOn: try count(a[0], "n_on"), nOff: try count(a[1], "n_off"), tau: a[2])
        return [Double(r)]
    case "onoff_z_bi":
        guard a.count == 3 else { throw arity(name, a.count) }
        if single {
            let r = try PhysStats.onoffZBi(nOn: try count(a[0], "n_on"), nOff: try count(a[1], "n_off"), tau: Float(a[2]))
            return [Double(r)]
        }
        let r = try PhysStats.onoffZBi(nOn: try count(a[0], "n_on"), nOff: try count(a[1], "n_off"), tau: a[2])
        return [Double(r)]
    case "fc_gauss_acceptance":
        guard a.count == 2 else { throw arity(name, a.count) }
        if single {
            let r = try PhysStats.fcGaussAcceptance(m: Float(a[0]), cl: Float(a[1]))
            return [Double(r.lower), Double(r.upper)]
        }
        let r = try PhysStats.fcGaussAcceptance(m: a[0], cl: a[1])
        return [Double(r.lower), Double(r.upper)]
    case "fc_gauss_interval":
        guard a.count == 2 else { throw arity(name, a.count) }
        if single {
            let r = try PhysStats.fcGaussInterval(x: Float(a[0]), cl: Float(a[1]))
            return [Double(r.lower), Double(r.upper)]
        }
        let r = try PhysStats.fcGaussInterval(x: a[0], cl: a[1])
        return [Double(r.lower), Double(r.upper)]
    case "fc_gauss_interval_sigma":
        guard a.count == 3 else { throw arity(name, a.count) }
        if single {
            let r = try PhysStats.fcGaussIntervalSigma(x: Float(a[0]), sigma: Float(a[1]), cl: Float(a[2]))
            return [Double(r.lower), Double(r.upper)]
        }
        let r = try PhysStats.fcGaussIntervalSigma(x: a[0], sigma: a[1], cl: a[2])
        return [Double(r.lower), Double(r.upper)]
    case "count_ratio_interval":
        guard a.count == 8 else { throw arity(name, a.count) }
        if single {
            let r = try PhysStats.countRatioInterval(a: try count(a[0], "a"), b: try count(a[1], "b"), exposureA: Float(a[2]), exposureB: Float(a[3]), cl: Float(a[4]), method: try count(a[5], "method"), priorA: Float(a[6]), priorB: Float(a[7]))
            return [Double(r.lower), r.upper.map { Double($0) } ?? Double.nan]
        }
        let r = try PhysStats.countRatioInterval(a: try count(a[0], "a"), b: try count(a[1], "b"), exposureA: a[2], exposureB: a[3], cl: a[4], method: try count(a[5], "method"), priorA: a[6], priorB: a[7])
        return [Double(r.lower), r.upper.map { Double($0) } ?? Double.nan]
    case "hardness_ratio_interval":
        guard a.count == 8 else { throw arity(name, a.count) }
        if single {
            let r = try PhysStats.hardnessRatioInterval(hard: try count(a[0], "hard"), soft: try count(a[1], "soft"), exposureHard: Float(a[2]), exposureSoft: Float(a[3]), cl: Float(a[4]), method: try count(a[5], "method"), priorA: Float(a[6]), priorB: Float(a[7]))
            return [Double(r.lower), r.upper.map { Double($0) } ?? Double.nan]
        }
        let r = try PhysStats.hardnessRatioInterval(hard: try count(a[0], "hard"), soft: try count(a[1], "soft"), exposureHard: a[2], exposureSoft: a[3], cl: a[4], method: try count(a[5], "method"), priorA: a[6], priorB: a[7])
        return [Double(r.lower), r.upper.map { Double($0) } ?? Double.nan]
    default:
        return nil
    }
}

/// Call the measured form and the propagate form by the C name; nil when unknown.
func dispatchUncertain(
    _ name: String, _ c: [UInt32], _ v: [Double], _ d: [Double]
) throws -> UncertainCase? {
    switch name {
    case "asimov_discovery_z":
        let m = try PhysStats.asimovDiscoveryZ(s: Measured(value: v[0], stdDev: d[0]), b: Measured(value: v[1], stdDev: d[1]))
        let p = try PhysStats.asimovDiscoveryZPropagate(values: v, stdDevs: d, correlation: nil)
        let out = c.count > 0 ? Int(c[0]) : 0
        return UncertainCase(measured: [m], propagated: p, output: out, counts: 0)
    case "asimov_discovery_z_unc":
        let m = try PhysStats.asimovDiscoveryZUnc(s: Measured(value: v[0], stdDev: d[0]), b: Measured(value: v[1], stdDev: d[1]), sigmaB: Measured(value: v[2], stdDev: d[2]))
        let p = try PhysStats.asimovDiscoveryZUncPropagate(values: v, stdDevs: d, correlation: nil)
        let out = c.count > 0 ? Int(c[0]) : 0
        return UncertainCase(measured: [m], propagated: p, output: out, counts: 0)
    case "asimov_exclusion_z":
        let m = try PhysStats.asimovExclusionZ(s: Measured(value: v[0], stdDev: d[0]), b: Measured(value: v[1], stdDev: d[1]))
        let p = try PhysStats.asimovExclusionZPropagate(values: v, stdDevs: d, correlation: nil)
        let out = c.count > 0 ? Int(c[0]) : 0
        return UncertainCase(measured: [m], propagated: p, output: out, counts: 0)
    case "normal_sf":
        let m = try PhysStats.normalSf(z: Measured(value: v[0], stdDev: d[0]))
        let p = try PhysStats.normalSfPropagate(values: v, stdDevs: d, correlation: nil)
        let out = c.count > 0 ? Int(c[0]) : 0
        return UncertainCase(measured: [m], propagated: p, output: out, counts: 0)
    case "normal_cdf":
        let m = try PhysStats.normalCdf(z: Measured(value: v[0], stdDev: d[0]))
        let p = try PhysStats.normalCdfPropagate(values: v, stdDevs: d, correlation: nil)
        let out = c.count > 0 ? Int(c[0]) : 0
        return UncertainCase(measured: [m], propagated: p, output: out, counts: 0)
    case "z_from_p":
        let m = try PhysStats.zFromP(p: Measured(value: v[0], stdDev: d[0]))
        let p = try PhysStats.zFromPPropagate(values: v, stdDevs: d, correlation: nil)
        let out = c.count > 0 ? Int(c[0]) : 0
        return UncertainCase(measured: [m], propagated: p, output: out, counts: 0)
    case "cls_from_q":
        let m = try PhysStats.clsFromQ(q: Measured(value: v[0], stdDev: d[0]), qAsimov: Measured(value: v[1], stdDev: d[1]))
        let p = try PhysStats.clsFromQPropagate(values: v, stdDevs: d, correlation: nil)
        let out = c.count > 0 ? Int(c[0]) : 0
        return UncertainCase(measured: [m], propagated: p, output: out, counts: 0)
    case "expected_cls_limit":
        let m = try PhysStats.expectedClsLimit(sigma: Measured(value: v[0], stdDev: d[0]), cl: Measured(value: v[1], stdDev: d[1]), nSigma: Measured(value: v[2], stdDev: d[2]))
        let p = try PhysStats.expectedClsLimitPropagate(values: v, stdDevs: d, correlation: nil)
        let out = c.count > 0 ? Int(c[0]) : 0
        return UncertainCase(measured: [m], propagated: p, output: out, counts: 0)
    case "gross_vitells_p_global":
        let m = try PhysStats.grossVitellsPGlobal(q: Measured(value: v[0], stdDev: d[0]), nRef: Measured(value: v[1], stdDev: d[1]), qRef: Measured(value: v[2], stdDev: d[2]))
        let p = try PhysStats.grossVitellsPGlobalPropagate(values: v, stdDevs: d, correlation: nil)
        let out = c.count > 0 ? Int(c[0]) : 0
        return UncertainCase(measured: [m], propagated: p, output: out, counts: 0)
    case "trials_factor":
        let m = try PhysStats.trialsFactor(q: Measured(value: v[0], stdDev: d[0]), nRef: Measured(value: v[1], stdDev: d[1]), qRef: Measured(value: v[2], stdDev: d[2]))
        let p = try PhysStats.trialsFactorPropagate(values: v, stdDevs: d, correlation: nil)
        let out = c.count > 0 ? Int(c[0]) : 0
        return UncertainCase(measured: [m], propagated: p, output: out, counts: 0)
    case "sidak_p_global":
        let m = try PhysStats.sidakPGlobal(pLocal: Measured(value: v[0], stdDev: d[0]), trials: Measured(value: v[1], stdDev: d[1]))
        let p = try PhysStats.sidakPGlobalPropagate(values: v, stdDevs: d, correlation: nil)
        let out = c.count > 0 ? Int(c[0]) : 0
        return UncertainCase(measured: [m], propagated: p, output: out, counts: 0)
    case "li_ma_z":
        let m = try PhysStats.liMaZ(nOn: c[0], nOff: c[1], alpha: Measured(value: v[0], stdDev: d[0]))
        let p = try PhysStats.liMaZPropagate(nOn: c[0], nOff: c[1], values: v, stdDevs: d, correlation: nil)
        let out = c.count > 2 ? Int(c[2]) : 0
        return UncertainCase(measured: [m], propagated: p, output: out, counts: 2)
    case "onoff_profile_b":
        let m = try PhysStats.onoffProfileB(nOn: c[0], nOff: c[1], tau: Measured(value: v[0], stdDev: d[0]), s: Measured(value: v[1], stdDev: d[1]))
        let p = try PhysStats.onoffProfileBPropagate(nOn: c[0], nOff: c[1], values: v, stdDevs: d, correlation: nil)
        let out = c.count > 2 ? Int(c[2]) : 0
        return UncertainCase(measured: [m], propagated: p, output: out, counts: 2)
    case "onoff_q":
        let m = try PhysStats.onoffQ(nOn: c[0], nOff: c[1], tau: Measured(value: v[0], stdDev: d[0]), s: Measured(value: v[1], stdDev: d[1]))
        let p = try PhysStats.onoffQPropagate(nOn: c[0], nOff: c[1], values: v, stdDevs: d, correlation: nil)
        let out = c.count > 2 ? Int(c[2]) : 0
        return UncertainCase(measured: [m], propagated: p, output: out, counts: 2)
    case "poisson_pmf":
        let m = try PhysStats.poissonPmf(n: c[0], mu: Measured(value: v[0], stdDev: d[0]))
        let p = try PhysStats.poissonPmfPropagate(n: c[0], values: v, stdDevs: d, correlation: nil)
        let out = c.count > 1 ? Int(c[1]) : 0
        return UncertainCase(measured: [m], propagated: p, output: out, counts: 1)
    case "poisson_cdf":
        let m = try PhysStats.poissonCdf(n: c[0], mu: Measured(value: v[0], stdDev: d[0]))
        let p = try PhysStats.poissonCdfPropagate(n: c[0], values: v, stdDevs: d, correlation: nil)
        let out = c.count > 1 ? Int(c[1]) : 0
        return UncertainCase(measured: [m], propagated: p, output: out, counts: 1)
    case "poisson_sf":
        let m = try PhysStats.poissonSf(n: c[0], mu: Measured(value: v[0], stdDev: d[0]))
        let p = try PhysStats.poissonSfPropagate(n: c[0], values: v, stdDevs: d, correlation: nil)
        let out = c.count > 1 ? Int(c[1]) : 0
        return UncertainCase(measured: [m], propagated: p, output: out, counts: 1)
    case "cls_upper_limit":
        let m = try PhysStats.clsUpperLimit(n: c[0], b: Measured(value: v[0], stdDev: d[0]), cl: Measured(value: v[1], stdDev: d[1]))
        let p = try PhysStats.clsUpperLimitPropagate(n: c[0], values: v, stdDevs: d, correlation: nil)
        let out = c.count > 1 ? Int(c[1]) : 0
        return UncertainCase(measured: [m], propagated: p, output: out, counts: 1)
    case "lr_discovery_z":
        let m = try PhysStats.lrDiscoveryZ(n: c[0], b: Measured(value: v[0], stdDev: d[0]))
        let p = try PhysStats.lrDiscoveryZPropagate(n: c[0], values: v, stdDevs: d, correlation: nil)
        let out = c.count > 1 ? Int(c[1]) : 0
        return UncertainCase(measured: [m], propagated: p, output: out, counts: 1)
    case "upper_limit":
        let m = try PhysStats.upperLimit(n: c[0], cl: Measured(value: v[0], stdDev: d[0]))
        let p = try PhysStats.upperLimitPropagate(n: c[0], values: v, stdDevs: d, correlation: nil)
        let out = c.count > 1 ? Int(c[1]) : 0
        return UncertainCase(measured: [m], propagated: p, output: out, counts: 1)
    case "lower_limit":
        let m = try PhysStats.lowerLimit(n: c[0], cl: Measured(value: v[0], stdDev: d[0]))
        let p = try PhysStats.lowerLimitPropagate(n: c[0], values: v, stdDevs: d, correlation: nil)
        let out = c.count > 1 ? Int(c[1]) : 0
        return UncertainCase(measured: [m], propagated: p, output: out, counts: 1)
    case "p_value_from_q":
        let m = try PhysStats.pValueFromQ(q: Measured(value: v[0], stdDev: d[0]))
        let p = try PhysStats.pValueFromQPropagate(values: v, stdDevs: d, correlation: nil)
        let out = c.count > 0 ? Int(c[0]) : 0
        return UncertainCase(measured: m, propagated: p, output: out, counts: 0)
    case "p_value_q_tilde":
        let m = try PhysStats.pValueQTilde(q: Measured(value: v[0], stdDev: d[0]), muOverSigma: Measured(value: v[1], stdDev: d[1]))
        let p = try PhysStats.pValueQTildePropagate(values: v, stdDevs: d, correlation: nil)
        let out = c.count > 0 ? Int(c[0]) : 0
        return UncertainCase(measured: m, propagated: p, output: out, counts: 0)
    case "discovery_p_value":
        let m = try PhysStats.discoveryPValue(n: c[0], b: Measured(value: v[0], stdDev: d[0]))
        let p = try PhysStats.discoveryPValuePropagate(n: c[0], values: v, stdDevs: d, correlation: nil)
        let out = c.count > 1 ? Int(c[1]) : 0
        return UncertainCase(measured: m, propagated: p, output: out, counts: 1)
    case "fc_interval":
        let m = try PhysStats.fcInterval(n: c[0], b: Measured(value: v[0], stdDev: d[0]), cl: Measured(value: v[1], stdDev: d[1]), step: Measured(value: v[2], stdDev: d[2]), muMax: Measured(value: v[3], stdDev: d[3]))
        let p = try PhysStats.fcIntervalPropagate(n: c[0], values: v, stdDevs: d, correlation: nil)
        let out = c.count > 1 ? Int(c[1]) : 0
        return UncertainCase(measured: m, propagated: p, output: out, counts: 1)
    case "central_interval":
        let m = try PhysStats.centralInterval(n: c[0], cl: Measured(value: v[0], stdDev: d[0]))
        let p = try PhysStats.centralIntervalPropagate(n: c[0], values: v, stdDevs: d, correlation: nil)
        let out = c.count > 1 ? Int(c[1]) : 0
        return UncertainCase(measured: m, propagated: p, output: out, counts: 1)
    case "cls_values":
        let m = try PhysStats.clsValues(n: c[0], s: Measured(value: v[0], stdDev: d[0]), b: Measured(value: v[1], stdDev: d[1]))
        let p = try PhysStats.clsValuesPropagate(n: c[0], values: v, stdDevs: d, correlation: nil)
        let out = c.count > 1 ? Int(c[1]) : 0
        return UncertainCase(measured: m, propagated: p, output: out, counts: 1)
    case "cls_expected_limits":
        let m = try PhysStats.clsExpectedLimits(b: Measured(value: v[0], stdDev: d[0]), cl: Measured(value: v[1], stdDev: d[1]))
        let p = try PhysStats.clsExpectedLimitsPropagate(values: v, stdDevs: d, correlation: nil)
        let out = c.count > 0 ? Int(c[0]) : 0
        return UncertainCase(measured: m, propagated: p, output: out, counts: 0)
    default:
        return nil
    }
}
