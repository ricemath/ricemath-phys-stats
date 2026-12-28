// DO NOT EDIT: written by tools/gen_swift.py from the C headers.
// Run `python3 tools/gen_swift.py` after a change of the C headers.

import CRiceMathPhysStats

extension PhysStats {
    /// Call `rm_physstats_asimov_discovery_z`.
    public static func asimovDiscoveryZ(s: Double, b: Double) throws -> Double {
        var out: Double = 0
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_asimov_discovery_z(s, b, &out, &detail)
        try PhysStats.check(code, detail)
        return out
    }

    /// Call `rm_physstats_asimov_discovery_z_f32`.
    public static func asimovDiscoveryZ(s: Float, b: Float) throws -> Float {
        var out: Float = 0
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_asimov_discovery_z_f32(s, b, &out, &detail)
        try PhysStats.check(code, detail)
        return out
    }

    /// Call `rm_physstats_asimov_discovery_z_unc`.
    public static func asimovDiscoveryZUnc(s: Double, b: Double, sigmaB: Double) throws -> Double {
        var out: Double = 0
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_asimov_discovery_z_unc(s, b, sigmaB, &out, &detail)
        try PhysStats.check(code, detail)
        return out
    }

    /// Call `rm_physstats_asimov_discovery_z_unc_f32`.
    public static func asimovDiscoveryZUnc(s: Float, b: Float, sigmaB: Float) throws -> Float {
        var out: Float = 0
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_asimov_discovery_z_unc_f32(s, b, sigmaB, &out, &detail)
        try PhysStats.check(code, detail)
        return out
    }

    /// Call `rm_physstats_asimov_exclusion_z`.
    public static func asimovExclusionZ(s: Double, b: Double) throws -> Double {
        var out: Double = 0
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_asimov_exclusion_z(s, b, &out, &detail)
        try PhysStats.check(code, detail)
        return out
    }

    /// Call `rm_physstats_asimov_exclusion_z_f32`.
    public static func asimovExclusionZ(s: Float, b: Float) throws -> Float {
        var out: Float = 0
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_asimov_exclusion_z_f32(s, b, &out, &detail)
        try PhysStats.check(code, detail)
        return out
    }

    /// Call `rm_physstats_normal_sf`.
    public static func normalSf(z: Double) throws -> Double {
        var out: Double = 0
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_normal_sf(z, &out, &detail)
        try PhysStats.check(code, detail)
        return out
    }

    /// Call `rm_physstats_normal_sf_f32`.
    public static func normalSf(z: Float) throws -> Float {
        var out: Float = 0
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_normal_sf_f32(z, &out, &detail)
        try PhysStats.check(code, detail)
        return out
    }

    /// Call `rm_physstats_normal_cdf`.
    public static func normalCdf(z: Double) throws -> Double {
        var out: Double = 0
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_normal_cdf(z, &out, &detail)
        try PhysStats.check(code, detail)
        return out
    }

    /// Call `rm_physstats_normal_cdf_f32`.
    public static func normalCdf(z: Float) throws -> Float {
        var out: Float = 0
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_normal_cdf_f32(z, &out, &detail)
        try PhysStats.check(code, detail)
        return out
    }

    /// Call `rm_physstats_z_from_p`.
    public static func zFromP(p: Double) throws -> Double {
        var out: Double = 0
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_z_from_p(p, &out, &detail)
        try PhysStats.check(code, detail)
        return out
    }

    /// Call `rm_physstats_z_from_p_f32`.
    public static func zFromP(p: Float) throws -> Float {
        var out: Float = 0
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_z_from_p_f32(p, &out, &detail)
        try PhysStats.check(code, detail)
        return out
    }

    /// Call `rm_physstats_p_value_from_q`.
    public static func pValueFromQ(q: Double) throws -> PValueZ {
        var out: (Double, Double) = (0, 0)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_p_value_from_q(q, &out, &detail)
        try PhysStats.check(code, detail)
        return PValueZ(p: out.0, z: out.1)
    }

    /// Call `rm_physstats_p_value_from_q_f32`.
    public static func pValueFromQ(q: Float) throws -> PValueZF32 {
        var out: (Float, Float) = (0, 0)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_p_value_from_q_f32(q, &out, &detail)
        try PhysStats.check(code, detail)
        return PValueZF32(p: out.0, z: out.1)
    }

    /// Call `rm_physstats_p_value_q_tilde`.
    public static func pValueQTilde(q: Double, muOverSigma: Double) throws -> PValueZ {
        var out: (Double, Double) = (0, 0)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_p_value_q_tilde(q, muOverSigma, &out, &detail)
        try PhysStats.check(code, detail)
        return PValueZ(p: out.0, z: out.1)
    }

    /// Call `rm_physstats_p_value_q_tilde_f32`.
    public static func pValueQTilde(q: Float, muOverSigma: Float) throws -> PValueZF32 {
        var out: (Float, Float) = (0, 0)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_p_value_q_tilde_f32(q, muOverSigma, &out, &detail)
        try PhysStats.check(code, detail)
        return PValueZF32(p: out.0, z: out.1)
    }

    /// Call `rm_physstats_cls_from_q`.
    public static func clsFromQ(q: Double, qAsimov: Double) throws -> Double {
        var out: Double = 0
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_cls_from_q(q, qAsimov, &out, &detail)
        try PhysStats.check(code, detail)
        return out
    }

    /// Call `rm_physstats_cls_from_q_f32`.
    public static func clsFromQ(q: Float, qAsimov: Float) throws -> Float {
        var out: Float = 0
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_cls_from_q_f32(q, qAsimov, &out, &detail)
        try PhysStats.check(code, detail)
        return out
    }

    /// Call `rm_physstats_expected_cls_limit`.
    public static func expectedClsLimit(sigma: Double, cl: Double, nSigma: Double) throws -> Double {
        var out: Double = 0
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_expected_cls_limit(sigma, cl, nSigma, &out, &detail)
        try PhysStats.check(code, detail)
        return out
    }

    /// Call `rm_physstats_expected_cls_limit_f32`.
    public static func expectedClsLimit(sigma: Float, cl: Float, nSigma: Float) throws -> Float {
        var out: Float = 0
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_expected_cls_limit_f32(sigma, cl, nSigma, &out, &detail)
        try PhysStats.check(code, detail)
        return out
    }

    /// Call `rm_physstats_gross_vitells_p_global`.
    public static func grossVitellsPGlobal(q: Double, nRef: Double, qRef: Double) throws -> Double {
        var out: Double = 0
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_gross_vitells_p_global(q, nRef, qRef, &out, &detail)
        try PhysStats.check(code, detail)
        return out
    }

    /// Call `rm_physstats_gross_vitells_p_global_f32`.
    public static func grossVitellsPGlobal(q: Float, nRef: Float, qRef: Float) throws -> Float {
        var out: Float = 0
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_gross_vitells_p_global_f32(q, nRef, qRef, &out, &detail)
        try PhysStats.check(code, detail)
        return out
    }

    /// Call `rm_physstats_trials_factor`.
    public static func trialsFactor(q: Double, nRef: Double, qRef: Double) throws -> Double {
        var out: Double = 0
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_trials_factor(q, nRef, qRef, &out, &detail)
        try PhysStats.check(code, detail)
        return out
    }

    /// Call `rm_physstats_trials_factor_f32`.
    public static func trialsFactor(q: Float, nRef: Float, qRef: Float) throws -> Float {
        var out: Float = 0
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_trials_factor_f32(q, nRef, qRef, &out, &detail)
        try PhysStats.check(code, detail)
        return out
    }

    /// Call `rm_physstats_sidak_p_global`.
    public static func sidakPGlobal(pLocal: Double, trials: Double) throws -> Double {
        var out: Double = 0
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_sidak_p_global(pLocal, trials, &out, &detail)
        try PhysStats.check(code, detail)
        return out
    }

    /// Call `rm_physstats_sidak_p_global_f32`.
    public static func sidakPGlobal(pLocal: Float, trials: Float) throws -> Float {
        var out: Float = 0
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_sidak_p_global_f32(pLocal, trials, &out, &detail)
        try PhysStats.check(code, detail)
        return out
    }

    /// Call `rm_physstats_li_ma_z`.
    public static func liMaZ(nOn: UInt32, nOff: UInt32, alpha: Double) throws -> Double {
        var out: Double = 0
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_li_ma_z(nOn, nOff, alpha, &out, &detail)
        try PhysStats.check(code, detail)
        return out
    }

    /// Call `rm_physstats_li_ma_z_f32`.
    public static func liMaZ(nOn: UInt32, nOff: UInt32, alpha: Float) throws -> Float {
        var out: Float = 0
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_li_ma_z_f32(nOn, nOff, alpha, &out, &detail)
        try PhysStats.check(code, detail)
        return out
    }

    /// Call `rm_physstats_onoff_profile_b`.
    public static func onoffProfileB(nOn: UInt32, nOff: UInt32, tau: Double, s: Double) throws -> Double {
        var out: Double = 0
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_onoff_profile_b(nOn, nOff, tau, s, &out, &detail)
        try PhysStats.check(code, detail)
        return out
    }

    /// Call `rm_physstats_onoff_profile_b_f32`.
    public static func onoffProfileB(nOn: UInt32, nOff: UInt32, tau: Float, s: Float) throws -> Float {
        var out: Float = 0
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_onoff_profile_b_f32(nOn, nOff, tau, s, &out, &detail)
        try PhysStats.check(code, detail)
        return out
    }

    /// Call `rm_physstats_onoff_q`.
    public static func onoffQ(nOn: UInt32, nOff: UInt32, tau: Double, s: Double) throws -> Double {
        var out: Double = 0
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_onoff_q(nOn, nOff, tau, s, &out, &detail)
        try PhysStats.check(code, detail)
        return out
    }

    /// Call `rm_physstats_onoff_q_f32`.
    public static func onoffQ(nOn: UInt32, nOff: UInt32, tau: Float, s: Float) throws -> Float {
        var out: Float = 0
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_onoff_q_f32(nOn, nOff, tau, s, &out, &detail)
        try PhysStats.check(code, detail)
        return out
    }

    /// Call `rm_physstats_poisson_pmf`.
    public static func poissonPmf(n: UInt32, mu: Double) throws -> Double {
        var out: Double = 0
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_poisson_pmf(n, mu, &out, &detail)
        try PhysStats.check(code, detail)
        return out
    }

    /// Call `rm_physstats_poisson_pmf_f32`.
    public static func poissonPmf(n: UInt32, mu: Float) throws -> Float {
        var out: Float = 0
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_poisson_pmf_f32(n, mu, &out, &detail)
        try PhysStats.check(code, detail)
        return out
    }

    /// Call `rm_physstats_poisson_cdf`.
    public static func poissonCdf(n: UInt32, mu: Double) throws -> Double {
        var out: Double = 0
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_poisson_cdf(n, mu, &out, &detail)
        try PhysStats.check(code, detail)
        return out
    }

    /// Call `rm_physstats_poisson_cdf_f32`.
    public static func poissonCdf(n: UInt32, mu: Float) throws -> Float {
        var out: Float = 0
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_poisson_cdf_f32(n, mu, &out, &detail)
        try PhysStats.check(code, detail)
        return out
    }

    /// Call `rm_physstats_poisson_sf`.
    public static func poissonSf(n: UInt32, mu: Double) throws -> Double {
        var out: Double = 0
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_poisson_sf(n, mu, &out, &detail)
        try PhysStats.check(code, detail)
        return out
    }

    /// Call `rm_physstats_poisson_sf_f32`.
    public static func poissonSf(n: UInt32, mu: Float) throws -> Float {
        var out: Float = 0
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_poisson_sf_f32(n, mu, &out, &detail)
        try PhysStats.check(code, detail)
        return out
    }

    /// Call `rm_physstats_cls_values`.
    public static func clsValues(n: UInt32, s: Double, b: Double) throws -> ClsValues {
        var out: (Double, Double, Double) = (0, 0, 0)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_cls_values(n, s, b, &out, &detail)
        try PhysStats.check(code, detail)
        return ClsValues(clsb: out.0, clb: out.1, cls: out.2)
    }

    /// Call `rm_physstats_cls_values_f32`.
    public static func clsValues(n: UInt32, s: Float, b: Float) throws -> ClsValuesF32 {
        var out: (Float, Float, Float) = (0, 0, 0)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_cls_values_f32(n, s, b, &out, &detail)
        try PhysStats.check(code, detail)
        return ClsValuesF32(clsb: out.0, clb: out.1, cls: out.2)
    }

    /// Call `rm_physstats_cls_upper_limit`.
    public static func clsUpperLimit(n: UInt32, b: Double, cl: Double) throws -> Double {
        var out: Double = 0
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_cls_upper_limit(n, b, cl, &out, &detail)
        try PhysStats.check(code, detail)
        return out
    }

    /// Call `rm_physstats_cls_upper_limit_f32`.
    public static func clsUpperLimit(n: UInt32, b: Float, cl: Float) throws -> Float {
        var out: Float = 0
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_cls_upper_limit_f32(n, b, cl, &out, &detail)
        try PhysStats.check(code, detail)
        return out
    }

    /// Call `rm_physstats_cls_expected_limits`.
    public static func clsExpectedLimits(b: Double, cl: Double) throws -> ExpectedLimits {
        var out: (Double, Double, Double, Double, Double) = (0, 0, 0, 0, 0)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_cls_expected_limits(b, cl, &out, &detail)
        try PhysStats.check(code, detail)
        return ExpectedLimits(minusTwoSigma: out.0, minusOneSigma: out.1, median: out.2, plusOneSigma: out.3, plusTwoSigma: out.4)
    }

    /// Call `rm_physstats_cls_expected_limits_f32`.
    public static func clsExpectedLimits(b: Float, cl: Float) throws -> ExpectedLimitsF32 {
        var out: (Float, Float, Float, Float, Float) = (0, 0, 0, 0, 0)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_cls_expected_limits_f32(b, cl, &out, &detail)
        try PhysStats.check(code, detail)
        return ExpectedLimitsF32(minusTwoSigma: out.0, minusOneSigma: out.1, median: out.2, plusOneSigma: out.3, plusTwoSigma: out.4)
    }

    /// Call `rm_physstats_discovery_p_value`.
    public static func discoveryPValue(n: UInt32, b: Double) throws -> PValueZ {
        var out: (Double, Double) = (0, 0)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_discovery_p_value(n, b, &out, &detail)
        try PhysStats.check(code, detail)
        return PValueZ(p: out.0, z: out.1)
    }

    /// Call `rm_physstats_discovery_p_value_f32`.
    public static func discoveryPValue(n: UInt32, b: Float) throws -> PValueZF32 {
        var out: (Float, Float) = (0, 0)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_discovery_p_value_f32(n, b, &out, &detail)
        try PhysStats.check(code, detail)
        return PValueZF32(p: out.0, z: out.1)
    }

    /// Call `rm_physstats_lr_discovery_z`.
    public static func lrDiscoveryZ(n: UInt32, b: Double) throws -> Double {
        var out: Double = 0
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_lr_discovery_z(n, b, &out, &detail)
        try PhysStats.check(code, detail)
        return out
    }

    /// Call `rm_physstats_lr_discovery_z_f32`.
    public static func lrDiscoveryZ(n: UInt32, b: Float) throws -> Float {
        var out: Float = 0
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_lr_discovery_z_f32(n, b, &out, &detail)
        try PhysStats.check(code, detail)
        return out
    }

    /// Call `rm_physstats_discovery_count`.
    public static func discoveryCount(b: Double, z: Double) throws -> UInt32 {
        var out: UInt32 = 0
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_discovery_count(b, z, &out, &detail)
        try PhysStats.check(code, detail)
        return out
    }

    /// Call `rm_physstats_discovery_count_f32`.
    public static func discoveryCount(b: Float, z: Float) throws -> UInt32 {
        var out: UInt32 = 0
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_discovery_count_f32(b, z, &out, &detail)
        try PhysStats.check(code, detail)
        return out
    }

    /// Call `rm_physstats_fc_acceptance`.
    public static func fcAcceptance(mu: Double, b: Double, cl: Double) throws -> CountInterval {
        var out: (UInt32, UInt32) = (0, 0)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_fc_acceptance(mu, b, cl, &out, &detail)
        try PhysStats.check(code, detail)
        return CountInterval(lower: out.0, upper: out.1)
    }

    /// Call `rm_physstats_fc_acceptance_f32`.
    public static func fcAcceptance(mu: Float, b: Float, cl: Float) throws -> CountIntervalF32 {
        var out: (UInt32, UInt32) = (0, 0)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_fc_acceptance_f32(mu, b, cl, &out, &detail)
        try PhysStats.check(code, detail)
        return CountIntervalF32(lower: out.0, upper: out.1)
    }

    /// Call `rm_physstats_fc_interval`.
    public static func fcInterval(n: UInt32, b: Double, cl: Double, step: Double, muMax: Double) throws -> Interval {
        var out: (Double, Double) = (0, 0)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_fc_interval(n, b, cl, step, muMax, &out, &detail)
        try PhysStats.check(code, detail)
        return Interval(lower: out.0, upper: out.1)
    }

    /// Call `rm_physstats_fc_interval_f32`.
    public static func fcInterval(n: UInt32, b: Float, cl: Float, step: Float, muMax: Float) throws -> IntervalF32 {
        var out: (Float, Float) = (0, 0)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_fc_interval_f32(n, b, cl, step, muMax, &out, &detail)
        try PhysStats.check(code, detail)
        return IntervalF32(lower: out.0, upper: out.1)
    }

    /// Call `rm_physstats_upper_limit`.
    public static func upperLimit(n: UInt32, cl: Double) throws -> Double {
        var out: Double = 0
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_upper_limit(n, cl, &out, &detail)
        try PhysStats.check(code, detail)
        return out
    }

    /// Call `rm_physstats_upper_limit_f32`.
    public static func upperLimit(n: UInt32, cl: Float) throws -> Float {
        var out: Float = 0
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_upper_limit_f32(n, cl, &out, &detail)
        try PhysStats.check(code, detail)
        return out
    }

    /// Call `rm_physstats_lower_limit`.
    public static func lowerLimit(n: UInt32, cl: Double) throws -> Double {
        var out: Double = 0
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_lower_limit(n, cl, &out, &detail)
        try PhysStats.check(code, detail)
        return out
    }

    /// Call `rm_physstats_lower_limit_f32`.
    public static func lowerLimit(n: UInt32, cl: Float) throws -> Float {
        var out: Float = 0
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_lower_limit_f32(n, cl, &out, &detail)
        try PhysStats.check(code, detail)
        return out
    }

    /// Call `rm_physstats_central_interval`.
    public static func centralInterval(n: UInt32, cl: Double) throws -> Interval {
        var out: (Double, Double) = (0, 0)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_central_interval(n, cl, &out, &detail)
        try PhysStats.check(code, detail)
        return Interval(lower: out.0, upper: out.1)
    }

    /// Call `rm_physstats_central_interval_f32`.
    public static func centralInterval(n: UInt32, cl: Float) throws -> IntervalF32 {
        var out: (Float, Float) = (0, 0)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_central_interval_f32(n, cl, &out, &detail)
        try PhysStats.check(code, detail)
        return IntervalF32(lower: out.0, upper: out.1)
    }

    /// Call `rm_physstats_beta_cdf`.
    public static func betaCdf(x: Double, a: Double, b: Double) throws -> Double {
        var out: Double = 0
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_beta_cdf(x, a, b, &out, &detail)
        try PhysStats.check(code, detail)
        return out
    }

    /// Call `rm_physstats_beta_cdf_f32`.
    public static func betaCdf(x: Float, a: Float, b: Float) throws -> Float {
        var out: Float = 0
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_beta_cdf_f32(x, a, b, &out, &detail)
        try PhysStats.check(code, detail)
        return out
    }

    /// Call `rm_physstats_beta_quantile`.
    public static func betaQuantile(p: Double, a: Double, b: Double) throws -> Double {
        var out: Double = 0
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_beta_quantile(p, a, b, &out, &detail)
        try PhysStats.check(code, detail)
        return out
    }

    /// Call `rm_physstats_beta_quantile_f32`.
    public static func betaQuantile(p: Float, a: Float, b: Float) throws -> Float {
        var out: Float = 0
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_beta_quantile_f32(p, a, b, &out, &detail)
        try PhysStats.check(code, detail)
        return out
    }

    /// Call `rm_physstats_fraction_interval_bayes`.
    public static func fractionIntervalBayes(k: UInt32, n: UInt32, cl: Double, priorA: Double, priorB: Double) throws -> Interval {
        var out: (Double, Double) = (0, 0)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_fraction_interval_bayes(k, n, cl, priorA, priorB, &out, &detail)
        try PhysStats.check(code, detail)
        return Interval(lower: out.0, upper: out.1)
    }

    /// Call `rm_physstats_fraction_interval_bayes_f32`.
    public static func fractionIntervalBayes(k: UInt32, n: UInt32, cl: Float, priorA: Float, priorB: Float) throws -> IntervalF32 {
        var out: (Float, Float) = (0, 0)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_fraction_interval_bayes_f32(k, n, cl, priorA, priorB, &out, &detail)
        try PhysStats.check(code, detail)
        return IntervalF32(lower: out.0, upper: out.1)
    }

    /// Call `rm_physstats_fraction_median_bayes`.
    public static func fractionMedianBayes(k: UInt32, n: UInt32, priorA: Double, priorB: Double) throws -> Double {
        var out: Double = 0
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_fraction_median_bayes(k, n, priorA, priorB, &out, &detail)
        try PhysStats.check(code, detail)
        return out
    }

    /// Call `rm_physstats_fraction_median_bayes_f32`.
    public static func fractionMedianBayes(k: UInt32, n: UInt32, priorA: Float, priorB: Float) throws -> Float {
        var out: Float = 0
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_fraction_median_bayes_f32(k, n, priorA, priorB, &out, &detail)
        try PhysStats.check(code, detail)
        return out
    }

    /// Call `rm_physstats_fraction_interval_exact`.
    public static func fractionIntervalExact(k: UInt32, n: UInt32, cl: Double) throws -> Interval {
        var out: (Double, Double) = (0, 0)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_fraction_interval_exact(k, n, cl, &out, &detail)
        try PhysStats.check(code, detail)
        return Interval(lower: out.0, upper: out.1)
    }

    /// Call `rm_physstats_fraction_interval_exact_f32`.
    public static func fractionIntervalExact(k: UInt32, n: UInt32, cl: Float) throws -> IntervalF32 {
        var out: (Float, Float) = (0, 0)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_fraction_interval_exact_f32(k, n, cl, &out, &detail)
        try PhysStats.check(code, detail)
        return IntervalF32(lower: out.0, upper: out.1)
    }

    /// Call `rm_physstats_fraction_interval_wilson`.
    public static func fractionIntervalWilson(k: UInt32, n: UInt32, cl: Double) throws -> Interval {
        var out: (Double, Double) = (0, 0)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_fraction_interval_wilson(k, n, cl, &out, &detail)
        try PhysStats.check(code, detail)
        return Interval(lower: out.0, upper: out.1)
    }

    /// Call `rm_physstats_fraction_interval_wilson_f32`.
    public static func fractionIntervalWilson(k: UInt32, n: UInt32, cl: Float) throws -> IntervalF32 {
        var out: (Float, Float) = (0, 0)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_fraction_interval_wilson_f32(k, n, cl, &out, &detail)
        try PhysStats.check(code, detail)
        return IntervalF32(lower: out.0, upper: out.1)
    }

    /// Call `rm_physstats_cash`.
    public static func cash(counts: [UInt32], model: [Double]) throws -> Double {
        guard counts.count == model.count else {
            throw PhysStatsError.lengthMismatch("model")
        }
        var out: Double = 0
        var detail = RmPhysstatsErrorDetail()
        let code = counts.withUnsafeBufferPointer { counts in
            model.withUnsafeBufferPointer { model in
                rm_physstats_cash(counts.baseAddress, model.baseAddress, counts.count, &out, &detail)
            }
        }
        try PhysStats.check(code, detail)
        return out
    }

    /// Call `rm_physstats_cash_f32`.
    public static func cash(counts: [UInt32], model: [Float]) throws -> Float {
        guard counts.count == model.count else {
            throw PhysStatsError.lengthMismatch("model")
        }
        var out: Float = 0
        var detail = RmPhysstatsErrorDetail()
        let code = counts.withUnsafeBufferPointer { counts in
            model.withUnsafeBufferPointer { model in
                rm_physstats_cash_f32(counts.baseAddress, model.baseAddress, counts.count, &out, &detail)
            }
        }
        try PhysStats.check(code, detail)
        return out
    }

    /// Call `rm_physstats_cstat`.
    public static func cstat(counts: [UInt32], model: [Double]) throws -> Double {
        guard counts.count == model.count else {
            throw PhysStatsError.lengthMismatch("model")
        }
        var out: Double = 0
        var detail = RmPhysstatsErrorDetail()
        let code = counts.withUnsafeBufferPointer { counts in
            model.withUnsafeBufferPointer { model in
                rm_physstats_cstat(counts.baseAddress, model.baseAddress, counts.count, &out, &detail)
            }
        }
        try PhysStats.check(code, detail)
        return out
    }

    /// Call `rm_physstats_cstat_f32`.
    public static func cstat(counts: [UInt32], model: [Float]) throws -> Float {
        guard counts.count == model.count else {
            throw PhysStatsError.lengthMismatch("model")
        }
        var out: Float = 0
        var detail = RmPhysstatsErrorDetail()
        let code = counts.withUnsafeBufferPointer { counts in
            model.withUnsafeBufferPointer { model in
                rm_physstats_cstat_f32(counts.baseAddress, model.baseAddress, counts.count, &out, &detail)
            }
        }
        try PhysStats.check(code, detail)
        return out
    }

    /// Call `rm_physstats_cstat_expected`.
    public static func cstatExpected(model: [Double]) throws -> Interval {
        var out: (Double, Double) = (0, 0)
        var detail = RmPhysstatsErrorDetail()
        let code = model.withUnsafeBufferPointer { model in
            rm_physstats_cstat_expected(model.baseAddress, model.count, &out, &detail)
        }
        try PhysStats.check(code, detail)
        return Interval(lower: out.0, upper: out.1)
    }

    /// Call `rm_physstats_cstat_expected_f32`.
    public static func cstatExpected(model: [Float]) throws -> IntervalF32 {
        var out: (Float, Float) = (0, 0)
        var detail = RmPhysstatsErrorDetail()
        let code = model.withUnsafeBufferPointer { model in
            rm_physstats_cstat_expected_f32(model.baseAddress, model.count, &out, &detail)
        }
        try PhysStats.check(code, detail)
        return IntervalF32(lower: out.0, upper: out.1)
    }

    /// Call `rm_physstats_wstat`.
    public static func wstat(onCounts: [UInt32], offCounts: [UInt32], modelSignal: [Double], tau: Double) throws -> Double {
        guard onCounts.count == offCounts.count else {
            throw PhysStatsError.lengthMismatch("off_counts")
        }
        guard onCounts.count == modelSignal.count else {
            throw PhysStatsError.lengthMismatch("model_signal")
        }
        var out: Double = 0
        var detail = RmPhysstatsErrorDetail()
        let code = onCounts.withUnsafeBufferPointer { onCounts in
            offCounts.withUnsafeBufferPointer { offCounts in
                modelSignal.withUnsafeBufferPointer { modelSignal in
                    rm_physstats_wstat(onCounts.baseAddress, offCounts.baseAddress, modelSignal.baseAddress, onCounts.count, tau, &out, &detail)
                }
            }
        }
        try PhysStats.check(code, detail)
        return out
    }

    /// Call `rm_physstats_wstat_f32`.
    public static func wstat(onCounts: [UInt32], offCounts: [UInt32], modelSignal: [Float], tau: Float) throws -> Float {
        guard onCounts.count == offCounts.count else {
            throw PhysStatsError.lengthMismatch("off_counts")
        }
        guard onCounts.count == modelSignal.count else {
            throw PhysStatsError.lengthMismatch("model_signal")
        }
        var out: Float = 0
        var detail = RmPhysstatsErrorDetail()
        let code = onCounts.withUnsafeBufferPointer { onCounts in
            offCounts.withUnsafeBufferPointer { offCounts in
                modelSignal.withUnsafeBufferPointer { modelSignal in
                    rm_physstats_wstat_f32(onCounts.baseAddress, offCounts.baseAddress, modelSignal.baseAddress, onCounts.count, tau, &out, &detail)
                }
            }
        }
        try PhysStats.check(code, detail)
        return out
    }

    /// Call `rm_physstats_onoff_p_bi`.
    public static func onoffPBi(nOn: UInt32, nOff: UInt32, tau: Double) throws -> Double {
        var out: Double = 0
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_onoff_p_bi(nOn, nOff, tau, &out, &detail)
        try PhysStats.check(code, detail)
        return out
    }

    /// Call `rm_physstats_onoff_p_bi_f32`.
    public static func onoffPBi(nOn: UInt32, nOff: UInt32, tau: Float) throws -> Float {
        var out: Float = 0
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_onoff_p_bi_f32(nOn, nOff, tau, &out, &detail)
        try PhysStats.check(code, detail)
        return out
    }

    /// Call `rm_physstats_onoff_z_bi`.
    public static func onoffZBi(nOn: UInt32, nOff: UInt32, tau: Double) throws -> Double {
        var out: Double = 0
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_onoff_z_bi(nOn, nOff, tau, &out, &detail)
        try PhysStats.check(code, detail)
        return out
    }

    /// Call `rm_physstats_onoff_z_bi_f32`.
    public static func onoffZBi(nOn: UInt32, nOff: UInt32, tau: Float) throws -> Float {
        var out: Float = 0
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_onoff_z_bi_f32(nOn, nOff, tau, &out, &detail)
        try PhysStats.check(code, detail)
        return out
    }

    /// Call `rm_physstats_fc_gauss_acceptance`.
    public static func fcGaussAcceptance(m: Double, cl: Double) throws -> Interval {
        var out: (Double, Double) = (0, 0)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_fc_gauss_acceptance(m, cl, &out, &detail)
        try PhysStats.check(code, detail)
        return Interval(lower: out.0, upper: out.1)
    }

    /// Call `rm_physstats_fc_gauss_acceptance_f32`.
    public static func fcGaussAcceptance(m: Float, cl: Float) throws -> IntervalF32 {
        var out: (Float, Float) = (0, 0)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_fc_gauss_acceptance_f32(m, cl, &out, &detail)
        try PhysStats.check(code, detail)
        return IntervalF32(lower: out.0, upper: out.1)
    }

    /// Call `rm_physstats_fc_gauss_interval`.
    public static func fcGaussInterval(x: Double, cl: Double) throws -> Interval {
        var out: (Double, Double) = (0, 0)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_fc_gauss_interval(x, cl, &out, &detail)
        try PhysStats.check(code, detail)
        return Interval(lower: out.0, upper: out.1)
    }

    /// Call `rm_physstats_fc_gauss_interval_f32`.
    public static func fcGaussInterval(x: Float, cl: Float) throws -> IntervalF32 {
        var out: (Float, Float) = (0, 0)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_fc_gauss_interval_f32(x, cl, &out, &detail)
        try PhysStats.check(code, detail)
        return IntervalF32(lower: out.0, upper: out.1)
    }

    /// Call `rm_physstats_fc_gauss_interval_sigma`.
    public static func fcGaussIntervalSigma(x: Double, sigma: Double, cl: Double) throws -> Interval {
        var out: (Double, Double) = (0, 0)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_fc_gauss_interval_sigma(x, sigma, cl, &out, &detail)
        try PhysStats.check(code, detail)
        return Interval(lower: out.0, upper: out.1)
    }

    /// Call `rm_physstats_fc_gauss_interval_sigma_f32`.
    public static func fcGaussIntervalSigma(x: Float, sigma: Float, cl: Float) throws -> IntervalF32 {
        var out: (Float, Float) = (0, 0)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_fc_gauss_interval_sigma_f32(x, sigma, cl, &out, &detail)
        try PhysStats.check(code, detail)
        return IntervalF32(lower: out.0, upper: out.1)
    }

    /// Call `rm_physstats_count_ratio_interval`.
    public static func countRatioInterval(a: UInt32, b: UInt32, exposureA: Double, exposureB: Double, cl: Double, method: UInt32, priorA: Double, priorB: Double) throws -> RatioInterval {
        var out: (Double, Double) = (0, 0)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_count_ratio_interval(a, b, exposureA, exposureB, cl, method, priorA, priorB, &out, &detail)
        if code & 255 == 6 { return RatioInterval(lower: out.0, upper: nil) }
        try PhysStats.check(code, detail)
        return RatioInterval(lower: out.0, upper: out.1)
    }

    /// Call `rm_physstats_count_ratio_interval_f32`.
    public static func countRatioInterval(a: UInt32, b: UInt32, exposureA: Float, exposureB: Float, cl: Float, method: UInt32, priorA: Float, priorB: Float) throws -> RatioIntervalF32 {
        var out: (Float, Float) = (0, 0)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_count_ratio_interval_f32(a, b, exposureA, exposureB, cl, method, priorA, priorB, &out, &detail)
        if code & 255 == 6 { return RatioIntervalF32(lower: out.0, upper: nil) }
        try PhysStats.check(code, detail)
        return RatioIntervalF32(lower: out.0, upper: out.1)
    }

    /// Call `rm_physstats_hardness_ratio_interval`.
    public static func hardnessRatioInterval(hard: UInt32, soft: UInt32, exposureHard: Double, exposureSoft: Double, cl: Double, method: UInt32, priorA: Double, priorB: Double) throws -> RatioInterval {
        var out: (Double, Double) = (0, 0)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_hardness_ratio_interval(hard, soft, exposureHard, exposureSoft, cl, method, priorA, priorB, &out, &detail)
        if code & 255 == 6 { return RatioInterval(lower: out.0, upper: nil) }
        try PhysStats.check(code, detail)
        return RatioInterval(lower: out.0, upper: out.1)
    }

    /// Call `rm_physstats_hardness_ratio_interval_f32`.
    public static func hardnessRatioInterval(hard: UInt32, soft: UInt32, exposureHard: Float, exposureSoft: Float, cl: Float, method: UInt32, priorA: Float, priorB: Float) throws -> RatioIntervalF32 {
        var out: (Float, Float) = (0, 0)
        var detail = RmPhysstatsErrorDetail()
        let code = rm_physstats_hardness_ratio_interval_f32(hard, soft, exposureHard, exposureSoft, cl, method, priorA, priorB, &out, &detail)
        if code & 255 == 6 { return RatioIntervalF32(lower: out.0, upper: nil) }
        try PhysStats.check(code, detail)
        return RatioIntervalF32(lower: out.0, upper: out.1)
    }
}
