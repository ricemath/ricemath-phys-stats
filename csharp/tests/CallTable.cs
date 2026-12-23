// Generated table: function name to a call that returns the result components.
using RiceMath.PhysStats;

internal static class CallTable
{
    private static double[] R(double x) => new[] { x };
    private static double[] R(float x) => new[] { (double)x };
    private static double[] R(uint x) => new[] { (double)x };
    private static double[] R(PValueZ v) => new[] { v.P, v.Z };
    private static double[] R(PValueZF32 v) => new[] { (double)v.P, (double)v.Z };
    private static double[] R(Interval v) => new[] { v.Lower, v.Upper };
    private static double[] R(IntervalF32 v) => new[] { (double)v.Lower, (double)v.Upper };
    private static double[] R(CountInterval v) => new[] { (double)v.Lower, (double)v.Upper };
    private static double[] R(ClsValues v) => new[] { v.Clsb, v.Clb, v.Cls };
    private static double[] R(ClsValuesF32 v) => new[] { (double)v.Clsb, (double)v.Clb, (double)v.Cls };
    private static double[] R(ExpectedLimits v) => new[] { v.MinusTwoSigma, v.MinusOneSigma, v.Median, v.PlusOneSigma, v.PlusTwoSigma };
    private static double[] R(ExpectedLimitsF32 v) => new[] { (double)v.MinusTwoSigma, (double)v.MinusOneSigma, (double)v.Median, (double)v.PlusOneSigma, (double)v.PlusTwoSigma };

    internal static readonly Dictionary<string, Func<double[], double[]>> Calls = new()
    {
        ["asimov_discovery_z"] = a => R(PhysStats.AsimovDiscoveryZ(a[0], a[1])),
        ["asimov_discovery_z_f32"] = a => R(PhysStats.AsimovDiscoveryZ((float)a[0], (float)a[1])),
        ["asimov_discovery_z_unc"] = a => R(PhysStats.AsimovDiscoveryZUnc(a[0], a[1], a[2])),
        ["asimov_discovery_z_unc_f32"] = a => R(PhysStats.AsimovDiscoveryZUnc((float)a[0], (float)a[1], (float)a[2])),
        ["asimov_exclusion_z"] = a => R(PhysStats.AsimovExclusionZ(a[0], a[1])),
        ["asimov_exclusion_z_f32"] = a => R(PhysStats.AsimovExclusionZ((float)a[0], (float)a[1])),
        ["normal_sf"] = a => R(PhysStats.NormalSf(a[0])),
        ["normal_sf_f32"] = a => R(PhysStats.NormalSf((float)a[0])),
        ["normal_cdf"] = a => R(PhysStats.NormalCdf(a[0])),
        ["normal_cdf_f32"] = a => R(PhysStats.NormalCdf((float)a[0])),
        ["z_from_p"] = a => R(PhysStats.ZFromP(a[0])),
        ["z_from_p_f32"] = a => R(PhysStats.ZFromP((float)a[0])),
        ["p_value_from_q"] = a => R(PhysStats.PValueFromQ(a[0])),
        ["p_value_from_q_f32"] = a => R(PhysStats.PValueFromQ((float)a[0])),
        ["p_value_q_tilde"] = a => R(PhysStats.PValueQTilde(a[0], a[1])),
        ["p_value_q_tilde_f32"] = a => R(PhysStats.PValueQTilde((float)a[0], (float)a[1])),
        ["cls_from_q"] = a => R(PhysStats.ClsFromQ(a[0], a[1])),
        ["cls_from_q_f32"] = a => R(PhysStats.ClsFromQ((float)a[0], (float)a[1])),
        ["expected_cls_limit"] = a => R(PhysStats.ExpectedClsLimit(a[0], a[1], a[2])),
        ["expected_cls_limit_f32"] = a => R(PhysStats.ExpectedClsLimit((float)a[0], (float)a[1], (float)a[2])),
        ["gross_vitells_p_global"] = a => R(PhysStats.GrossVitellsPGlobal(a[0], a[1], a[2])),
        ["gross_vitells_p_global_f32"] = a => R(PhysStats.GrossVitellsPGlobal((float)a[0], (float)a[1], (float)a[2])),
        ["trials_factor"] = a => R(PhysStats.TrialsFactor(a[0], a[1], a[2])),
        ["trials_factor_f32"] = a => R(PhysStats.TrialsFactor((float)a[0], (float)a[1], (float)a[2])),
        ["sidak_p_global"] = a => R(PhysStats.SidakPGlobal(a[0], a[1])),
        ["sidak_p_global_f32"] = a => R(PhysStats.SidakPGlobal((float)a[0], (float)a[1])),
        ["li_ma_z"] = a => R(PhysStats.LiMaZ((uint)a[0], (uint)a[1], a[2])),
        ["li_ma_z_f32"] = a => R(PhysStats.LiMaZ((uint)a[0], (uint)a[1], (float)a[2])),
        ["onoff_profile_b"] = a => R(PhysStats.OnoffProfileB((uint)a[0], (uint)a[1], a[2], a[3])),
        ["onoff_profile_b_f32"] = a => R(PhysStats.OnoffProfileB((uint)a[0], (uint)a[1], (float)a[2], (float)a[3])),
        ["onoff_q"] = a => R(PhysStats.OnoffQ((uint)a[0], (uint)a[1], a[2], a[3])),
        ["onoff_q_f32"] = a => R(PhysStats.OnoffQ((uint)a[0], (uint)a[1], (float)a[2], (float)a[3])),
        ["poisson_pmf"] = a => R(PhysStats.PoissonPmf((uint)a[0], a[1])),
        ["poisson_pmf_f32"] = a => R(PhysStats.PoissonPmf((uint)a[0], (float)a[1])),
        ["poisson_cdf"] = a => R(PhysStats.PoissonCdf((uint)a[0], a[1])),
        ["poisson_cdf_f32"] = a => R(PhysStats.PoissonCdf((uint)a[0], (float)a[1])),
        ["poisson_sf"] = a => R(PhysStats.PoissonSf((uint)a[0], a[1])),
        ["poisson_sf_f32"] = a => R(PhysStats.PoissonSf((uint)a[0], (float)a[1])),
        ["cls_values"] = a => R(PhysStats.ClsValues((uint)a[0], a[1], a[2])),
        ["cls_values_f32"] = a => R(PhysStats.ClsValues((uint)a[0], (float)a[1], (float)a[2])),
        ["cls_upper_limit"] = a => R(PhysStats.ClsUpperLimit((uint)a[0], a[1], a[2])),
        ["cls_upper_limit_f32"] = a => R(PhysStats.ClsUpperLimit((uint)a[0], (float)a[1], (float)a[2])),
        ["cls_expected_limits"] = a => R(PhysStats.ClsExpectedLimits(a[0], a[1])),
        ["cls_expected_limits_f32"] = a => R(PhysStats.ClsExpectedLimits((float)a[0], (float)a[1])),
        ["discovery_p_value"] = a => R(PhysStats.DiscoveryPValue((uint)a[0], a[1])),
        ["discovery_p_value_f32"] = a => R(PhysStats.DiscoveryPValue((uint)a[0], (float)a[1])),
        ["lr_discovery_z"] = a => R(PhysStats.LrDiscoveryZ((uint)a[0], a[1])),
        ["lr_discovery_z_f32"] = a => R(PhysStats.LrDiscoveryZ((uint)a[0], (float)a[1])),
        ["discovery_count"] = a => R(PhysStats.DiscoveryCount(a[0], a[1])),
        ["discovery_count_f32"] = a => R(PhysStats.DiscoveryCount((float)a[0], (float)a[1])),
        ["fc_acceptance"] = a => R(PhysStats.FcAcceptance(a[0], a[1], a[2])),
        ["fc_acceptance_f32"] = a => R(PhysStats.FcAcceptance((float)a[0], (float)a[1], (float)a[2])),
        ["fc_interval"] = a => R(PhysStats.FcInterval((uint)a[0], a[1], a[2], a[3], a[4])),
        ["fc_interval_f32"] = a => R(PhysStats.FcInterval((uint)a[0], (float)a[1], (float)a[2], (float)a[3], (float)a[4])),
        ["upper_limit"] = a => R(PhysStats.UpperLimit((uint)a[0], a[1])),
        ["upper_limit_f32"] = a => R(PhysStats.UpperLimit((uint)a[0], (float)a[1])),
        ["lower_limit"] = a => R(PhysStats.LowerLimit((uint)a[0], a[1])),
        ["lower_limit_f32"] = a => R(PhysStats.LowerLimit((uint)a[0], (float)a[1])),
        ["central_interval"] = a => R(PhysStats.CentralInterval((uint)a[0], a[1])),
        ["central_interval_f32"] = a => R(PhysStats.CentralInterval((uint)a[0], (float)a[1])),
    };
}
