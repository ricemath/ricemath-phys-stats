// Overloads for numbers with an uncertainty; they call the C functions that end in _propagate.
using RiceMath.PhysStats.Uncertainty;

namespace RiceMath.PhysStats;

public static partial class PhysStats
{
    /// <summary>Call asimov_discovery_z with measured inputs, one <see cref="Measured"/> for each real input in the order of the plain call.</summary>
    public static UncertainResult AsimovDiscoveryZ(Measured s, Measured b)
    {
        ReadOnlySpan<double> values = stackalloc double[] { s.Value, b.Value };
        ReadOnlySpan<double> stdDevs = stackalloc double[] { s.StdDev, b.StdDev };
        return AsimovDiscoveryZPropagate(values, stdDevs);
    }

    /// <summary>Call asimov_discovery_z with arrays of values and standard deviations and a row-major correlation matrix (empty means independent inputs).</summary>
    public static UncertainResult AsimovDiscoveryZPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        return Propagator.Run("asimov_discovery_z", Array.Empty<uint>(), new[] { "s", "b" }, new[] { "r" }, values, stdDevs, correlation)[0].Get();
    }

    /// <summary>Call asimov_discovery_z_unc with measured inputs, one <see cref="Measured"/> for each real input in the order of the plain call.</summary>
    public static UncertainResult AsimovDiscoveryZUnc(Measured s, Measured b, Measured sigmaB)
    {
        ReadOnlySpan<double> values = stackalloc double[] { s.Value, b.Value, sigmaB.Value };
        ReadOnlySpan<double> stdDevs = stackalloc double[] { s.StdDev, b.StdDev, sigmaB.StdDev };
        return AsimovDiscoveryZUncPropagate(values, stdDevs);
    }

    /// <summary>Call asimov_discovery_z_unc with arrays of values and standard deviations and a row-major correlation matrix (empty means independent inputs).</summary>
    public static UncertainResult AsimovDiscoveryZUncPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        return Propagator.Run("asimov_discovery_z_unc", Array.Empty<uint>(), new[] { "s", "b", "sigma_b" }, new[] { "r" }, values, stdDevs, correlation)[0].Get();
    }

    /// <summary>Call asimov_exclusion_z with measured inputs, one <see cref="Measured"/> for each real input in the order of the plain call.</summary>
    public static UncertainResult AsimovExclusionZ(Measured s, Measured b)
    {
        ReadOnlySpan<double> values = stackalloc double[] { s.Value, b.Value };
        ReadOnlySpan<double> stdDevs = stackalloc double[] { s.StdDev, b.StdDev };
        return AsimovExclusionZPropagate(values, stdDevs);
    }

    /// <summary>Call asimov_exclusion_z with arrays of values and standard deviations and a row-major correlation matrix (empty means independent inputs).</summary>
    public static UncertainResult AsimovExclusionZPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        return Propagator.Run("asimov_exclusion_z", Array.Empty<uint>(), new[] { "s", "b" }, new[] { "r" }, values, stdDevs, correlation)[0].Get();
    }

    /// <summary>Call normal_sf with measured inputs, one <see cref="Measured"/> for each real input in the order of the plain call.</summary>
    public static UncertainResult NormalSf(Measured z)
    {
        ReadOnlySpan<double> values = stackalloc double[] { z.Value };
        ReadOnlySpan<double> stdDevs = stackalloc double[] { z.StdDev };
        return NormalSfPropagate(values, stdDevs);
    }

    /// <summary>Call normal_sf with arrays of values and standard deviations and a row-major correlation matrix (empty means independent inputs).</summary>
    public static UncertainResult NormalSfPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        return Propagator.Run("normal_sf", Array.Empty<uint>(), new[] { "z" }, new[] { "r" }, values, stdDevs, correlation)[0].Get();
    }

    /// <summary>Call normal_cdf with measured inputs, one <see cref="Measured"/> for each real input in the order of the plain call.</summary>
    public static UncertainResult NormalCdf(Measured z)
    {
        ReadOnlySpan<double> values = stackalloc double[] { z.Value };
        ReadOnlySpan<double> stdDevs = stackalloc double[] { z.StdDev };
        return NormalCdfPropagate(values, stdDevs);
    }

    /// <summary>Call normal_cdf with arrays of values and standard deviations and a row-major correlation matrix (empty means independent inputs).</summary>
    public static UncertainResult NormalCdfPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        return Propagator.Run("normal_cdf", Array.Empty<uint>(), new[] { "z" }, new[] { "r" }, values, stdDevs, correlation)[0].Get();
    }

    /// <summary>Call z_from_p with measured inputs, one <see cref="Measured"/> for each real input in the order of the plain call.</summary>
    public static UncertainResult ZFromP(Measured p)
    {
        ReadOnlySpan<double> values = stackalloc double[] { p.Value };
        ReadOnlySpan<double> stdDevs = stackalloc double[] { p.StdDev };
        return ZFromPPropagate(values, stdDevs);
    }

    /// <summary>Call z_from_p with arrays of values and standard deviations and a row-major correlation matrix (empty means independent inputs).</summary>
    public static UncertainResult ZFromPPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        return Propagator.Run("z_from_p", Array.Empty<uint>(), new[] { "p" }, new[] { "r" }, values, stdDevs, correlation)[0].Get();
    }

    /// <summary>Call cls_from_q with measured inputs, one <see cref="Measured"/> for each real input in the order of the plain call.</summary>
    public static UncertainResult ClsFromQ(Measured q, Measured qAsimov)
    {
        ReadOnlySpan<double> values = stackalloc double[] { q.Value, qAsimov.Value };
        ReadOnlySpan<double> stdDevs = stackalloc double[] { q.StdDev, qAsimov.StdDev };
        return ClsFromQPropagate(values, stdDevs);
    }

    /// <summary>Call cls_from_q with arrays of values and standard deviations and a row-major correlation matrix (empty means independent inputs).</summary>
    public static UncertainResult ClsFromQPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        return Propagator.Run("cls_from_q", Array.Empty<uint>(), new[] { "q", "q_asimov" }, new[] { "r" }, values, stdDevs, correlation)[0].Get();
    }

    /// <summary>Call expected_cls_limit with measured inputs, one <see cref="Measured"/> for each real input in the order of the plain call.</summary>
    public static UncertainResult ExpectedClsLimit(Measured sigma, Measured cl, Measured nSigma)
    {
        ReadOnlySpan<double> values = stackalloc double[] { sigma.Value, cl.Value, nSigma.Value };
        ReadOnlySpan<double> stdDevs = stackalloc double[] { sigma.StdDev, cl.StdDev, nSigma.StdDev };
        return ExpectedClsLimitPropagate(values, stdDevs);
    }

    /// <summary>Call expected_cls_limit with arrays of values and standard deviations and a row-major correlation matrix (empty means independent inputs).</summary>
    public static UncertainResult ExpectedClsLimitPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        return Propagator.Run("expected_cls_limit", Array.Empty<uint>(), new[] { "sigma", "cl", "n_sigma" }, new[] { "r" }, values, stdDevs, correlation)[0].Get();
    }

    /// <summary>Call gross_vitells_p_global with measured inputs, one <see cref="Measured"/> for each real input in the order of the plain call.</summary>
    public static UncertainResult GrossVitellsPGlobal(Measured q, Measured nRef, Measured qRef)
    {
        ReadOnlySpan<double> values = stackalloc double[] { q.Value, nRef.Value, qRef.Value };
        ReadOnlySpan<double> stdDevs = stackalloc double[] { q.StdDev, nRef.StdDev, qRef.StdDev };
        return GrossVitellsPGlobalPropagate(values, stdDevs);
    }

    /// <summary>Call gross_vitells_p_global with arrays of values and standard deviations and a row-major correlation matrix (empty means independent inputs).</summary>
    public static UncertainResult GrossVitellsPGlobalPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        return Propagator.Run("gross_vitells_p_global", Array.Empty<uint>(), new[] { "q", "n_ref", "q_ref" }, new[] { "r" }, values, stdDevs, correlation)[0].Get();
    }

    /// <summary>Call trials_factor with measured inputs, one <see cref="Measured"/> for each real input in the order of the plain call.</summary>
    public static UncertainResult TrialsFactor(Measured q, Measured nRef, Measured qRef)
    {
        ReadOnlySpan<double> values = stackalloc double[] { q.Value, nRef.Value, qRef.Value };
        ReadOnlySpan<double> stdDevs = stackalloc double[] { q.StdDev, nRef.StdDev, qRef.StdDev };
        return TrialsFactorPropagate(values, stdDevs);
    }

    /// <summary>Call trials_factor with arrays of values and standard deviations and a row-major correlation matrix (empty means independent inputs).</summary>
    public static UncertainResult TrialsFactorPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        return Propagator.Run("trials_factor", Array.Empty<uint>(), new[] { "q", "n_ref", "q_ref" }, new[] { "r" }, values, stdDevs, correlation)[0].Get();
    }

    /// <summary>Call sidak_p_global with measured inputs, one <see cref="Measured"/> for each real input in the order of the plain call.</summary>
    public static UncertainResult SidakPGlobal(Measured pLocal, Measured trials)
    {
        ReadOnlySpan<double> values = stackalloc double[] { pLocal.Value, trials.Value };
        ReadOnlySpan<double> stdDevs = stackalloc double[] { pLocal.StdDev, trials.StdDev };
        return SidakPGlobalPropagate(values, stdDevs);
    }

    /// <summary>Call sidak_p_global with arrays of values and standard deviations and a row-major correlation matrix (empty means independent inputs).</summary>
    public static UncertainResult SidakPGlobalPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        return Propagator.Run("sidak_p_global", Array.Empty<uint>(), new[] { "p_local", "trials" }, new[] { "r" }, values, stdDevs, correlation)[0].Get();
    }

    /// <summary>Call li_ma_z with measured inputs, one <see cref="Measured"/> for each real input in the order of the plain call.</summary>
    public static UncertainResult LiMaZ(uint nOn, uint nOff, Measured alpha)
    {
        ReadOnlySpan<double> values = stackalloc double[] { alpha.Value };
        ReadOnlySpan<double> stdDevs = stackalloc double[] { alpha.StdDev };
        return LiMaZPropagate(nOn, nOff, values, stdDevs);
    }

    /// <summary>Call li_ma_z with arrays of values and standard deviations and a row-major correlation matrix (empty means independent inputs).</summary>
    public static UncertainResult LiMaZPropagate(uint nOn, uint nOff, ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        return Propagator.Run("li_ma_z", new uint[] { nOn, nOff }, new[] { "alpha" }, new[] { "r" }, values, stdDevs, correlation)[0].Get();
    }

    /// <summary>Call onoff_profile_b with measured inputs, one <see cref="Measured"/> for each real input in the order of the plain call.</summary>
    public static UncertainResult OnoffProfileB(uint nOn, uint nOff, Measured tau, Measured s)
    {
        ReadOnlySpan<double> values = stackalloc double[] { tau.Value, s.Value };
        ReadOnlySpan<double> stdDevs = stackalloc double[] { tau.StdDev, s.StdDev };
        return OnoffProfileBPropagate(nOn, nOff, values, stdDevs);
    }

    /// <summary>Call onoff_profile_b with arrays of values and standard deviations and a row-major correlation matrix (empty means independent inputs).</summary>
    public static UncertainResult OnoffProfileBPropagate(uint nOn, uint nOff, ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        return Propagator.Run("onoff_profile_b", new uint[] { nOn, nOff }, new[] { "tau", "s" }, new[] { "r" }, values, stdDevs, correlation)[0].Get();
    }

    /// <summary>Call onoff_q with measured inputs, one <see cref="Measured"/> for each real input in the order of the plain call.</summary>
    public static UncertainResult OnoffQ(uint nOn, uint nOff, Measured tau, Measured s)
    {
        ReadOnlySpan<double> values = stackalloc double[] { tau.Value, s.Value };
        ReadOnlySpan<double> stdDevs = stackalloc double[] { tau.StdDev, s.StdDev };
        return OnoffQPropagate(nOn, nOff, values, stdDevs);
    }

    /// <summary>Call onoff_q with arrays of values and standard deviations and a row-major correlation matrix (empty means independent inputs).</summary>
    public static UncertainResult OnoffQPropagate(uint nOn, uint nOff, ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        return Propagator.Run("onoff_q", new uint[] { nOn, nOff }, new[] { "tau", "s" }, new[] { "r" }, values, stdDevs, correlation)[0].Get();
    }

    /// <summary>Call poisson_pmf with measured inputs, one <see cref="Measured"/> for each real input in the order of the plain call.</summary>
    public static UncertainResult PoissonPmf(uint n, Measured mu)
    {
        ReadOnlySpan<double> values = stackalloc double[] { mu.Value };
        ReadOnlySpan<double> stdDevs = stackalloc double[] { mu.StdDev };
        return PoissonPmfPropagate(n, values, stdDevs);
    }

    /// <summary>Call poisson_pmf with arrays of values and standard deviations and a row-major correlation matrix (empty means independent inputs).</summary>
    public static UncertainResult PoissonPmfPropagate(uint n, ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        return Propagator.Run("poisson_pmf", new uint[] { n }, new[] { "mu" }, new[] { "r" }, values, stdDevs, correlation)[0].Get();
    }

    /// <summary>Call poisson_cdf with measured inputs, one <see cref="Measured"/> for each real input in the order of the plain call.</summary>
    public static UncertainResult PoissonCdf(uint n, Measured mu)
    {
        ReadOnlySpan<double> values = stackalloc double[] { mu.Value };
        ReadOnlySpan<double> stdDevs = stackalloc double[] { mu.StdDev };
        return PoissonCdfPropagate(n, values, stdDevs);
    }

    /// <summary>Call poisson_cdf with arrays of values and standard deviations and a row-major correlation matrix (empty means independent inputs).</summary>
    public static UncertainResult PoissonCdfPropagate(uint n, ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        return Propagator.Run("poisson_cdf", new uint[] { n }, new[] { "mu" }, new[] { "r" }, values, stdDevs, correlation)[0].Get();
    }

    /// <summary>Call poisson_sf with measured inputs, one <see cref="Measured"/> for each real input in the order of the plain call.</summary>
    public static UncertainResult PoissonSf(uint n, Measured mu)
    {
        ReadOnlySpan<double> values = stackalloc double[] { mu.Value };
        ReadOnlySpan<double> stdDevs = stackalloc double[] { mu.StdDev };
        return PoissonSfPropagate(n, values, stdDevs);
    }

    /// <summary>Call poisson_sf with arrays of values and standard deviations and a row-major correlation matrix (empty means independent inputs).</summary>
    public static UncertainResult PoissonSfPropagate(uint n, ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        return Propagator.Run("poisson_sf", new uint[] { n }, new[] { "mu" }, new[] { "r" }, values, stdDevs, correlation)[0].Get();
    }

    /// <summary>Call cls_upper_limit with measured inputs, one <see cref="Measured"/> for each real input in the order of the plain call.</summary>
    public static UncertainResult ClsUpperLimit(uint n, Measured b, Measured cl)
    {
        ReadOnlySpan<double> values = stackalloc double[] { b.Value, cl.Value };
        ReadOnlySpan<double> stdDevs = stackalloc double[] { b.StdDev, cl.StdDev };
        return ClsUpperLimitPropagate(n, values, stdDevs);
    }

    /// <summary>Call cls_upper_limit with arrays of values and standard deviations and a row-major correlation matrix (empty means independent inputs).</summary>
    public static UncertainResult ClsUpperLimitPropagate(uint n, ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        return Propagator.Run("cls_upper_limit", new uint[] { n }, new[] { "b", "cl" }, new[] { "r" }, values, stdDevs, correlation)[0].Get();
    }

    /// <summary>Call lr_discovery_z with measured inputs, one <see cref="Measured"/> for each real input in the order of the plain call.</summary>
    public static UncertainResult LrDiscoveryZ(uint n, Measured b)
    {
        ReadOnlySpan<double> values = stackalloc double[] { b.Value };
        ReadOnlySpan<double> stdDevs = stackalloc double[] { b.StdDev };
        return LrDiscoveryZPropagate(n, values, stdDevs);
    }

    /// <summary>Call lr_discovery_z with arrays of values and standard deviations and a row-major correlation matrix (empty means independent inputs).</summary>
    public static UncertainResult LrDiscoveryZPropagate(uint n, ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        return Propagator.Run("lr_discovery_z", new uint[] { n }, new[] { "b" }, new[] { "r" }, values, stdDevs, correlation)[0].Get();
    }

    /// <summary>Call upper_limit with measured inputs, one <see cref="Measured"/> for each real input in the order of the plain call.</summary>
    public static UncertainResult UpperLimit(uint n, Measured cl)
    {
        ReadOnlySpan<double> values = stackalloc double[] { cl.Value };
        ReadOnlySpan<double> stdDevs = stackalloc double[] { cl.StdDev };
        return UpperLimitPropagate(n, values, stdDevs);
    }

    /// <summary>Call upper_limit with arrays of values and standard deviations and a row-major correlation matrix (empty means independent inputs).</summary>
    public static UncertainResult UpperLimitPropagate(uint n, ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        return Propagator.Run("upper_limit", new uint[] { n }, new[] { "cl" }, new[] { "r" }, values, stdDevs, correlation)[0].Get();
    }

    /// <summary>Call lower_limit with measured inputs, one <see cref="Measured"/> for each real input in the order of the plain call.</summary>
    public static UncertainResult LowerLimit(uint n, Measured cl)
    {
        ReadOnlySpan<double> values = stackalloc double[] { cl.Value };
        ReadOnlySpan<double> stdDevs = stackalloc double[] { cl.StdDev };
        return LowerLimitPropagate(n, values, stdDevs);
    }

    /// <summary>Call lower_limit with arrays of values and standard deviations and a row-major correlation matrix (empty means independent inputs).</summary>
    public static UncertainResult LowerLimitPropagate(uint n, ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        return Propagator.Run("lower_limit", new uint[] { n }, new[] { "cl" }, new[] { "r" }, values, stdDevs, correlation)[0].Get();
    }

    /// <summary>Call p_value_from_q with measured inputs, one <see cref="Measured"/> for each real input in the order of the plain call.</summary>
    public static IReadOnlyList<UncertainOutput> PValueFromQ(Measured q)
    {
        ReadOnlySpan<double> values = stackalloc double[] { q.Value };
        ReadOnlySpan<double> stdDevs = stackalloc double[] { q.StdDev };
        return PValueFromQPropagate(values, stdDevs);
    }

    /// <summary>Call p_value_from_q with arrays of values and standard deviations and a row-major correlation matrix (empty means independent inputs).</summary>
    public static IReadOnlyList<UncertainOutput> PValueFromQPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        return Propagator.Run("p_value_from_q", Array.Empty<uint>(), new[] { "q" }, new[] { "p", "z" }, values, stdDevs, correlation);
    }

    /// <summary>Call p_value_q_tilde with measured inputs, one <see cref="Measured"/> for each real input in the order of the plain call.</summary>
    public static IReadOnlyList<UncertainOutput> PValueQTilde(Measured q, Measured muOverSigma)
    {
        ReadOnlySpan<double> values = stackalloc double[] { q.Value, muOverSigma.Value };
        ReadOnlySpan<double> stdDevs = stackalloc double[] { q.StdDev, muOverSigma.StdDev };
        return PValueQTildePropagate(values, stdDevs);
    }

    /// <summary>Call p_value_q_tilde with arrays of values and standard deviations and a row-major correlation matrix (empty means independent inputs).</summary>
    public static IReadOnlyList<UncertainOutput> PValueQTildePropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        return Propagator.Run("p_value_q_tilde", Array.Empty<uint>(), new[] { "q", "mu_over_sigma" }, new[] { "p", "z" }, values, stdDevs, correlation);
    }

    /// <summary>Call discovery_p_value with measured inputs, one <see cref="Measured"/> for each real input in the order of the plain call.</summary>
    public static IReadOnlyList<UncertainOutput> DiscoveryPValue(uint n, Measured b)
    {
        ReadOnlySpan<double> values = stackalloc double[] { b.Value };
        ReadOnlySpan<double> stdDevs = stackalloc double[] { b.StdDev };
        return DiscoveryPValuePropagate(n, values, stdDevs);
    }

    /// <summary>Call discovery_p_value with arrays of values and standard deviations and a row-major correlation matrix (empty means independent inputs).</summary>
    public static IReadOnlyList<UncertainOutput> DiscoveryPValuePropagate(uint n, ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        return Propagator.Run("discovery_p_value", new uint[] { n }, new[] { "b" }, new[] { "p", "z" }, values, stdDevs, correlation);
    }

    /// <summary>Call fc_interval with measured inputs, one <see cref="Measured"/> for each real input in the order of the plain call.</summary>
    public static IReadOnlyList<UncertainOutput> FcInterval(uint n, Measured b, Measured cl, Measured step, Measured muMax)
    {
        ReadOnlySpan<double> values = stackalloc double[] { b.Value, cl.Value, step.Value, muMax.Value };
        ReadOnlySpan<double> stdDevs = stackalloc double[] { b.StdDev, cl.StdDev, step.StdDev, muMax.StdDev };
        return FcIntervalPropagate(n, values, stdDevs);
    }

    /// <summary>Call fc_interval with arrays of values and standard deviations and a row-major correlation matrix (empty means independent inputs).</summary>
    public static IReadOnlyList<UncertainOutput> FcIntervalPropagate(uint n, ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        return Propagator.Run("fc_interval", new uint[] { n }, new[] { "b", "cl", "step", "mu_max" }, new[] { "lower", "upper" }, values, stdDevs, correlation);
    }

    /// <summary>Call central_interval with measured inputs, one <see cref="Measured"/> for each real input in the order of the plain call.</summary>
    public static IReadOnlyList<UncertainOutput> CentralInterval(uint n, Measured cl)
    {
        ReadOnlySpan<double> values = stackalloc double[] { cl.Value };
        ReadOnlySpan<double> stdDevs = stackalloc double[] { cl.StdDev };
        return CentralIntervalPropagate(n, values, stdDevs);
    }

    /// <summary>Call central_interval with arrays of values and standard deviations and a row-major correlation matrix (empty means independent inputs).</summary>
    public static IReadOnlyList<UncertainOutput> CentralIntervalPropagate(uint n, ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        return Propagator.Run("central_interval", new uint[] { n }, new[] { "cl" }, new[] { "lower", "upper" }, values, stdDevs, correlation);
    }

    /// <summary>Call cls_values with measured inputs, one <see cref="Measured"/> for each real input in the order of the plain call.</summary>
    public static IReadOnlyList<UncertainOutput> ClsValues(uint n, Measured s, Measured b)
    {
        ReadOnlySpan<double> values = stackalloc double[] { s.Value, b.Value };
        ReadOnlySpan<double> stdDevs = stackalloc double[] { s.StdDev, b.StdDev };
        return ClsValuesPropagate(n, values, stdDevs);
    }

    /// <summary>Call cls_values with arrays of values and standard deviations and a row-major correlation matrix (empty means independent inputs).</summary>
    public static IReadOnlyList<UncertainOutput> ClsValuesPropagate(uint n, ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        return Propagator.Run("cls_values", new uint[] { n }, new[] { "s", "b" }, new[] { "clsb", "clb", "cls" }, values, stdDevs, correlation);
    }

    /// <summary>Call cls_expected_limits with measured inputs, one <see cref="Measured"/> for each real input in the order of the plain call.</summary>
    public static IReadOnlyList<UncertainOutput> ClsExpectedLimits(Measured b, Measured cl)
    {
        ReadOnlySpan<double> values = stackalloc double[] { b.Value, cl.Value };
        ReadOnlySpan<double> stdDevs = stackalloc double[] { b.StdDev, cl.StdDev };
        return ClsExpectedLimitsPropagate(values, stdDevs);
    }

    /// <summary>Call cls_expected_limits with arrays of values and standard deviations and a row-major correlation matrix (empty means independent inputs).</summary>
    public static IReadOnlyList<UncertainOutput> ClsExpectedLimitsPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        return Propagator.Run("cls_expected_limits", Array.Empty<uint>(), new[] { "b", "cl" }, new[] { "minus_two_sigma", "minus_one_sigma", "median", "plus_one_sigma", "plus_two_sigma" }, values, stdDevs, correlation);
    }

}
