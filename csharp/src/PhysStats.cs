// Generated binding of the C header; the file is the source of the assembly.
using System.Runtime.InteropServices;

namespace RiceMath.PhysStats;

/// <summary>Result PValueZ.</summary>
public readonly record struct PValueZ(double P, double Z);

/// <summary>Result PValueZF32.</summary>
public readonly record struct PValueZF32(float P, float Z);

/// <summary>Result Interval.</summary>
public readonly record struct Interval(double Lower, double Upper);

/// <summary>Result IntervalF32.</summary>
public readonly record struct IntervalF32(float Lower, float Upper);

/// <summary>Result CountInterval.</summary>
public readonly record struct CountInterval(uint Lower, uint Upper);

/// <summary>Result ClsValues.</summary>
public readonly record struct ClsValues(double Clsb, double Clb, double Cls);

/// <summary>Result ClsValuesF32.</summary>
public readonly record struct ClsValuesF32(float Clsb, float Clb, float Cls);

/// <summary>Result ExpectedLimits.</summary>
public readonly record struct ExpectedLimits(double MinusTwoSigma, double MinusOneSigma, double Median, double PlusOneSigma, double PlusTwoSigma);

/// <summary>Result ExpectedLimitsF32.</summary>
public readonly record struct ExpectedLimitsF32(float MinusTwoSigma, float MinusOneSigma, float Median, float PlusOneSigma, float PlusTwoSigma);

internal static partial class Native
{
    internal const string Lib = "ricemath_phys_stats_capi";

    [LibraryImport(Lib, EntryPoint = "rm_physstats_asimov_discovery_z")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int AsimovDiscoveryZ(double s, double b, out double result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_asimov_discovery_z_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int AsimovDiscoveryZF32(float s, float b, out float result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_asimov_discovery_z_unc")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int AsimovDiscoveryZUnc(double s, double b, double sigmaB, out double result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_asimov_discovery_z_unc_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int AsimovDiscoveryZUncF32(float s, float b, float sigmaB, out float result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_asimov_exclusion_z")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int AsimovExclusionZ(double s, double b, out double result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_asimov_exclusion_z_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int AsimovExclusionZF32(float s, float b, out float result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_normal_sf")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int NormalSf(double z, out double result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_normal_sf_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int NormalSfF32(float z, out float result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_normal_cdf")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int NormalCdf(double z, out double result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_normal_cdf_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int NormalCdfF32(float z, out float result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_z_from_p")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int ZFromP(double p, out double result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_z_from_p_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int ZFromPF32(float p, out float result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_p_value_from_q")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int PValueFromQ(double q, Span<double> result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_p_value_from_q_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int PValueFromQF32(float q, Span<float> result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_p_value_q_tilde")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int PValueQTilde(double q, double muOverSigma, Span<double> result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_p_value_q_tilde_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int PValueQTildeF32(float q, float muOverSigma, Span<float> result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_cls_from_q")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int ClsFromQ(double q, double qAsimov, out double result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_cls_from_q_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int ClsFromQF32(float q, float qAsimov, out float result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_expected_cls_limit")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int ExpectedClsLimit(double sigma, double cl, double nSigma, out double result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_expected_cls_limit_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int ExpectedClsLimitF32(float sigma, float cl, float nSigma, out float result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_gross_vitells_p_global")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int GrossVitellsPGlobal(double q, double nRef, double qRef, out double result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_gross_vitells_p_global_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int GrossVitellsPGlobalF32(float q, float nRef, float qRef, out float result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_trials_factor")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int TrialsFactor(double q, double nRef, double qRef, out double result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_trials_factor_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int TrialsFactorF32(float q, float nRef, float qRef, out float result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_sidak_p_global")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int SidakPGlobal(double pLocal, double trials, out double result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_sidak_p_global_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int SidakPGlobalF32(float pLocal, float trials, out float result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_li_ma_z")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int LiMaZ(uint nOn, uint nOff, double alpha, out double result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_li_ma_z_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int LiMaZF32(uint nOn, uint nOff, float alpha, out float result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_onoff_profile_b")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int OnoffProfileB(uint nOn, uint nOff, double tau, double s, out double result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_onoff_profile_b_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int OnoffProfileBF32(uint nOn, uint nOff, float tau, float s, out float result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_onoff_q")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int OnoffQ(uint nOn, uint nOff, double tau, double s, out double result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_onoff_q_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int OnoffQF32(uint nOn, uint nOff, float tau, float s, out float result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_poisson_pmf")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int PoissonPmf(uint n, double mu, out double result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_poisson_pmf_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int PoissonPmfF32(uint n, float mu, out float result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_poisson_cdf")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int PoissonCdf(uint n, double mu, out double result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_poisson_cdf_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int PoissonCdfF32(uint n, float mu, out float result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_poisson_sf")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int PoissonSf(uint n, double mu, out double result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_poisson_sf_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int PoissonSfF32(uint n, float mu, out float result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_cls_values")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int ClsValues(uint n, double s, double b, Span<double> result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_cls_values_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int ClsValuesF32(uint n, float s, float b, Span<float> result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_cls_upper_limit")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int ClsUpperLimit(uint n, double b, double cl, out double result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_cls_upper_limit_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int ClsUpperLimitF32(uint n, float b, float cl, out float result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_cls_expected_limits")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int ClsExpectedLimits(double b, double cl, Span<double> result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_cls_expected_limits_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int ClsExpectedLimitsF32(float b, float cl, Span<float> result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_discovery_p_value")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int DiscoveryPValue(uint n, double b, Span<double> result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_discovery_p_value_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int DiscoveryPValueF32(uint n, float b, Span<float> result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_lr_discovery_z")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int LrDiscoveryZ(uint n, double b, out double result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_lr_discovery_z_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int LrDiscoveryZF32(uint n, float b, out float result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_discovery_count")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int DiscoveryCount(double b, double z, out uint result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_discovery_count_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int DiscoveryCountF32(float b, float z, out uint result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_fc_acceptance")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int FcAcceptance(double mu, double b, double cl, Span<uint> result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_fc_acceptance_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int FcAcceptanceF32(float mu, float b, float cl, Span<uint> result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_fc_interval")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int FcInterval(uint n, double b, double cl, double step, double muMax, Span<double> result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_fc_interval_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int FcIntervalF32(uint n, float b, float cl, float step, float muMax, Span<float> result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_upper_limit")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int UpperLimit(uint n, double cl, out double result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_upper_limit_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int UpperLimitF32(uint n, float cl, out float result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_lower_limit")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int LowerLimit(uint n, double cl, out double result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_lower_limit_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int LowerLimitF32(uint n, float cl, out float result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_central_interval")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int CentralInterval(uint n, double cl, Span<double> result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_central_interval_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int CentralIntervalF32(uint n, float cl, Span<float> result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_onoff_p_bi")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int OnoffPBi(uint nOn, uint nOff, double tau, out double result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_onoff_p_bi_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int OnoffPBiF32(uint nOn, uint nOff, float tau, out float result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_onoff_z_bi")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int OnoffZBi(uint nOn, uint nOff, double tau, out double result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_onoff_z_bi_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int OnoffZBiF32(uint nOn, uint nOff, float tau, out float result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_fc_gauss_acceptance")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int FcGaussAcceptance(double m, double cl, Span<double> result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_fc_gauss_acceptance_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int FcGaussAcceptanceF32(float m, float cl, Span<float> result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_fc_gauss_interval")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int FcGaussInterval(double x, double cl, Span<double> result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_fc_gauss_interval_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int FcGaussIntervalF32(float x, float cl, Span<float> result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_fc_gauss_interval_sigma")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int FcGaussIntervalSigma(double x, double sigma, double cl, Span<double> result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_fc_gauss_interval_sigma_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int FcGaussIntervalSigmaF32(float x, float sigma, float cl, Span<float> result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_error_kind_name")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial IntPtr ErrorKindName(int code);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_version")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial IntPtr Version();
}

/// <summary>Statistics for counting experiments.</summary>
public static partial class PhysStats
{
    static PhysStats() => Loader.Install();

    /// <summary>Return the version text of the native library.</summary>
    public static string Version() => Marshal.PtrToStringUTF8(Native.Version()) ?? string.Empty;

    /// <summary>Call asimov_discovery_z.</summary>
    public static double AsimovDiscoveryZ(double s, double b)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        int code = Native.AsimovDiscoveryZ(s, b, out double result, detail);
        PhysStatsException.Check(code, detail);
        return result;
    }

    /// <summary>Call asimov_discovery_z_f32.</summary>
    public static float AsimovDiscoveryZ(float s, float b)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        int code = Native.AsimovDiscoveryZF32(s, b, out float result, detail);
        PhysStatsException.Check(code, detail);
        return result;
    }

    /// <summary>Call asimov_discovery_z_unc.</summary>
    public static double AsimovDiscoveryZUnc(double s, double b, double sigmaB)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        int code = Native.AsimovDiscoveryZUnc(s, b, sigmaB, out double result, detail);
        PhysStatsException.Check(code, detail);
        return result;
    }

    /// <summary>Call asimov_discovery_z_unc_f32.</summary>
    public static float AsimovDiscoveryZUnc(float s, float b, float sigmaB)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        int code = Native.AsimovDiscoveryZUncF32(s, b, sigmaB, out float result, detail);
        PhysStatsException.Check(code, detail);
        return result;
    }

    /// <summary>Call asimov_exclusion_z.</summary>
    public static double AsimovExclusionZ(double s, double b)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        int code = Native.AsimovExclusionZ(s, b, out double result, detail);
        PhysStatsException.Check(code, detail);
        return result;
    }

    /// <summary>Call asimov_exclusion_z_f32.</summary>
    public static float AsimovExclusionZ(float s, float b)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        int code = Native.AsimovExclusionZF32(s, b, out float result, detail);
        PhysStatsException.Check(code, detail);
        return result;
    }

    /// <summary>Call normal_sf.</summary>
    public static double NormalSf(double z)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        int code = Native.NormalSf(z, out double result, detail);
        PhysStatsException.Check(code, detail);
        return result;
    }

    /// <summary>Call normal_sf_f32.</summary>
    public static float NormalSf(float z)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        int code = Native.NormalSfF32(z, out float result, detail);
        PhysStatsException.Check(code, detail);
        return result;
    }

    /// <summary>Call normal_cdf.</summary>
    public static double NormalCdf(double z)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        int code = Native.NormalCdf(z, out double result, detail);
        PhysStatsException.Check(code, detail);
        return result;
    }

    /// <summary>Call normal_cdf_f32.</summary>
    public static float NormalCdf(float z)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        int code = Native.NormalCdfF32(z, out float result, detail);
        PhysStatsException.Check(code, detail);
        return result;
    }

    /// <summary>Call z_from_p.</summary>
    public static double ZFromP(double p)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        int code = Native.ZFromP(p, out double result, detail);
        PhysStatsException.Check(code, detail);
        return result;
    }

    /// <summary>Call z_from_p_f32.</summary>
    public static float ZFromP(float p)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        int code = Native.ZFromPF32(p, out float result, detail);
        PhysStatsException.Check(code, detail);
        return result;
    }

    /// <summary>Call p_value_from_q.</summary>
    public static PValueZ PValueFromQ(double q)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        Span<double> result = stackalloc double[2];
        int code = Native.PValueFromQ(q, result, detail);
        PhysStatsException.Check(code, detail);
        return new PValueZ(result[0], result[1]);
    }

    /// <summary>Call p_value_from_q_f32.</summary>
    public static PValueZF32 PValueFromQ(float q)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        Span<float> result = stackalloc float[2];
        int code = Native.PValueFromQF32(q, result, detail);
        PhysStatsException.Check(code, detail);
        return new PValueZF32(result[0], result[1]);
    }

    /// <summary>Call p_value_q_tilde.</summary>
    public static PValueZ PValueQTilde(double q, double muOverSigma)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        Span<double> result = stackalloc double[2];
        int code = Native.PValueQTilde(q, muOverSigma, result, detail);
        PhysStatsException.Check(code, detail);
        return new PValueZ(result[0], result[1]);
    }

    /// <summary>Call p_value_q_tilde_f32.</summary>
    public static PValueZF32 PValueQTilde(float q, float muOverSigma)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        Span<float> result = stackalloc float[2];
        int code = Native.PValueQTildeF32(q, muOverSigma, result, detail);
        PhysStatsException.Check(code, detail);
        return new PValueZF32(result[0], result[1]);
    }

    /// <summary>Call cls_from_q.</summary>
    public static double ClsFromQ(double q, double qAsimov)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        int code = Native.ClsFromQ(q, qAsimov, out double result, detail);
        PhysStatsException.Check(code, detail);
        return result;
    }

    /// <summary>Call cls_from_q_f32.</summary>
    public static float ClsFromQ(float q, float qAsimov)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        int code = Native.ClsFromQF32(q, qAsimov, out float result, detail);
        PhysStatsException.Check(code, detail);
        return result;
    }

    /// <summary>Call expected_cls_limit.</summary>
    public static double ExpectedClsLimit(double sigma, double cl, double nSigma)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        int code = Native.ExpectedClsLimit(sigma, cl, nSigma, out double result, detail);
        PhysStatsException.Check(code, detail);
        return result;
    }

    /// <summary>Call expected_cls_limit_f32.</summary>
    public static float ExpectedClsLimit(float sigma, float cl, float nSigma)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        int code = Native.ExpectedClsLimitF32(sigma, cl, nSigma, out float result, detail);
        PhysStatsException.Check(code, detail);
        return result;
    }

    /// <summary>Call gross_vitells_p_global.</summary>
    public static double GrossVitellsPGlobal(double q, double nRef, double qRef)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        int code = Native.GrossVitellsPGlobal(q, nRef, qRef, out double result, detail);
        PhysStatsException.Check(code, detail);
        return result;
    }

    /// <summary>Call gross_vitells_p_global_f32.</summary>
    public static float GrossVitellsPGlobal(float q, float nRef, float qRef)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        int code = Native.GrossVitellsPGlobalF32(q, nRef, qRef, out float result, detail);
        PhysStatsException.Check(code, detail);
        return result;
    }

    /// <summary>Call trials_factor.</summary>
    public static double TrialsFactor(double q, double nRef, double qRef)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        int code = Native.TrialsFactor(q, nRef, qRef, out double result, detail);
        PhysStatsException.Check(code, detail);
        return result;
    }

    /// <summary>Call trials_factor_f32.</summary>
    public static float TrialsFactor(float q, float nRef, float qRef)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        int code = Native.TrialsFactorF32(q, nRef, qRef, out float result, detail);
        PhysStatsException.Check(code, detail);
        return result;
    }

    /// <summary>Call sidak_p_global.</summary>
    public static double SidakPGlobal(double pLocal, double trials)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        int code = Native.SidakPGlobal(pLocal, trials, out double result, detail);
        PhysStatsException.Check(code, detail);
        return result;
    }

    /// <summary>Call sidak_p_global_f32.</summary>
    public static float SidakPGlobal(float pLocal, float trials)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        int code = Native.SidakPGlobalF32(pLocal, trials, out float result, detail);
        PhysStatsException.Check(code, detail);
        return result;
    }

    /// <summary>Call li_ma_z.</summary>
    public static double LiMaZ(uint nOn, uint nOff, double alpha)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        int code = Native.LiMaZ(nOn, nOff, alpha, out double result, detail);
        PhysStatsException.Check(code, detail);
        return result;
    }

    /// <summary>Call li_ma_z_f32.</summary>
    public static float LiMaZ(uint nOn, uint nOff, float alpha)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        int code = Native.LiMaZF32(nOn, nOff, alpha, out float result, detail);
        PhysStatsException.Check(code, detail);
        return result;
    }

    /// <summary>Call onoff_profile_b.</summary>
    public static double OnoffProfileB(uint nOn, uint nOff, double tau, double s)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        int code = Native.OnoffProfileB(nOn, nOff, tau, s, out double result, detail);
        PhysStatsException.Check(code, detail);
        return result;
    }

    /// <summary>Call onoff_profile_b_f32.</summary>
    public static float OnoffProfileB(uint nOn, uint nOff, float tau, float s)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        int code = Native.OnoffProfileBF32(nOn, nOff, tau, s, out float result, detail);
        PhysStatsException.Check(code, detail);
        return result;
    }

    /// <summary>Call onoff_q.</summary>
    public static double OnoffQ(uint nOn, uint nOff, double tau, double s)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        int code = Native.OnoffQ(nOn, nOff, tau, s, out double result, detail);
        PhysStatsException.Check(code, detail);
        return result;
    }

    /// <summary>Call onoff_q_f32.</summary>
    public static float OnoffQ(uint nOn, uint nOff, float tau, float s)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        int code = Native.OnoffQF32(nOn, nOff, tau, s, out float result, detail);
        PhysStatsException.Check(code, detail);
        return result;
    }

    /// <summary>Call poisson_pmf.</summary>
    public static double PoissonPmf(uint n, double mu)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        int code = Native.PoissonPmf(n, mu, out double result, detail);
        PhysStatsException.Check(code, detail);
        return result;
    }

    /// <summary>Call poisson_pmf_f32.</summary>
    public static float PoissonPmf(uint n, float mu)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        int code = Native.PoissonPmfF32(n, mu, out float result, detail);
        PhysStatsException.Check(code, detail);
        return result;
    }

    /// <summary>Call poisson_cdf.</summary>
    public static double PoissonCdf(uint n, double mu)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        int code = Native.PoissonCdf(n, mu, out double result, detail);
        PhysStatsException.Check(code, detail);
        return result;
    }

    /// <summary>Call poisson_cdf_f32.</summary>
    public static float PoissonCdf(uint n, float mu)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        int code = Native.PoissonCdfF32(n, mu, out float result, detail);
        PhysStatsException.Check(code, detail);
        return result;
    }

    /// <summary>Call poisson_sf.</summary>
    public static double PoissonSf(uint n, double mu)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        int code = Native.PoissonSf(n, mu, out double result, detail);
        PhysStatsException.Check(code, detail);
        return result;
    }

    /// <summary>Call poisson_sf_f32.</summary>
    public static float PoissonSf(uint n, float mu)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        int code = Native.PoissonSfF32(n, mu, out float result, detail);
        PhysStatsException.Check(code, detail);
        return result;
    }

    /// <summary>Call cls_values.</summary>
    public static ClsValues ClsValues(uint n, double s, double b)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        Span<double> result = stackalloc double[3];
        int code = Native.ClsValues(n, s, b, result, detail);
        PhysStatsException.Check(code, detail);
        return new ClsValues(result[0], result[1], result[2]);
    }

    /// <summary>Call cls_values_f32.</summary>
    public static ClsValuesF32 ClsValues(uint n, float s, float b)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        Span<float> result = stackalloc float[3];
        int code = Native.ClsValuesF32(n, s, b, result, detail);
        PhysStatsException.Check(code, detail);
        return new ClsValuesF32(result[0], result[1], result[2]);
    }

    /// <summary>Call cls_upper_limit.</summary>
    public static double ClsUpperLimit(uint n, double b, double cl)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        int code = Native.ClsUpperLimit(n, b, cl, out double result, detail);
        PhysStatsException.Check(code, detail);
        return result;
    }

    /// <summary>Call cls_upper_limit_f32.</summary>
    public static float ClsUpperLimit(uint n, float b, float cl)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        int code = Native.ClsUpperLimitF32(n, b, cl, out float result, detail);
        PhysStatsException.Check(code, detail);
        return result;
    }

    /// <summary>Call cls_expected_limits.</summary>
    public static ExpectedLimits ClsExpectedLimits(double b, double cl)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        Span<double> result = stackalloc double[5];
        int code = Native.ClsExpectedLimits(b, cl, result, detail);
        PhysStatsException.Check(code, detail);
        return new ExpectedLimits(result[0], result[1], result[2], result[3], result[4]);
    }

    /// <summary>Call cls_expected_limits_f32.</summary>
    public static ExpectedLimitsF32 ClsExpectedLimits(float b, float cl)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        Span<float> result = stackalloc float[5];
        int code = Native.ClsExpectedLimitsF32(b, cl, result, detail);
        PhysStatsException.Check(code, detail);
        return new ExpectedLimitsF32(result[0], result[1], result[2], result[3], result[4]);
    }

    /// <summary>Call discovery_p_value.</summary>
    public static PValueZ DiscoveryPValue(uint n, double b)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        Span<double> result = stackalloc double[2];
        int code = Native.DiscoveryPValue(n, b, result, detail);
        PhysStatsException.Check(code, detail);
        return new PValueZ(result[0], result[1]);
    }

    /// <summary>Call discovery_p_value_f32.</summary>
    public static PValueZF32 DiscoveryPValue(uint n, float b)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        Span<float> result = stackalloc float[2];
        int code = Native.DiscoveryPValueF32(n, b, result, detail);
        PhysStatsException.Check(code, detail);
        return new PValueZF32(result[0], result[1]);
    }

    /// <summary>Call lr_discovery_z.</summary>
    public static double LrDiscoveryZ(uint n, double b)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        int code = Native.LrDiscoveryZ(n, b, out double result, detail);
        PhysStatsException.Check(code, detail);
        return result;
    }

    /// <summary>Call lr_discovery_z_f32.</summary>
    public static float LrDiscoveryZ(uint n, float b)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        int code = Native.LrDiscoveryZF32(n, b, out float result, detail);
        PhysStatsException.Check(code, detail);
        return result;
    }

    /// <summary>Call discovery_count.</summary>
    public static uint DiscoveryCount(double b, double z)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        int code = Native.DiscoveryCount(b, z, out uint result, detail);
        PhysStatsException.Check(code, detail);
        return result;
    }

    /// <summary>Call discovery_count_f32.</summary>
    public static uint DiscoveryCount(float b, float z)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        int code = Native.DiscoveryCountF32(b, z, out uint result, detail);
        PhysStatsException.Check(code, detail);
        return result;
    }

    /// <summary>Call fc_acceptance.</summary>
    public static CountInterval FcAcceptance(double mu, double b, double cl)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        Span<uint> result = stackalloc uint[2];
        int code = Native.FcAcceptance(mu, b, cl, result, detail);
        PhysStatsException.Check(code, detail);
        return new CountInterval(result[0], result[1]);
    }

    /// <summary>Call fc_acceptance_f32.</summary>
    public static CountInterval FcAcceptance(float mu, float b, float cl)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        Span<uint> result = stackalloc uint[2];
        int code = Native.FcAcceptanceF32(mu, b, cl, result, detail);
        PhysStatsException.Check(code, detail);
        return new CountInterval(result[0], result[1]);
    }

    /// <summary>Call fc_interval.</summary>
    public static Interval FcInterval(uint n, double b, double cl, double step, double muMax)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        Span<double> result = stackalloc double[2];
        int code = Native.FcInterval(n, b, cl, step, muMax, result, detail);
        PhysStatsException.Check(code, detail);
        return new Interval(result[0], result[1]);
    }

    /// <summary>Call fc_interval_f32.</summary>
    public static IntervalF32 FcInterval(uint n, float b, float cl, float step, float muMax)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        Span<float> result = stackalloc float[2];
        int code = Native.FcIntervalF32(n, b, cl, step, muMax, result, detail);
        PhysStatsException.Check(code, detail);
        return new IntervalF32(result[0], result[1]);
    }

    /// <summary>Call upper_limit.</summary>
    public static double UpperLimit(uint n, double cl)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        int code = Native.UpperLimit(n, cl, out double result, detail);
        PhysStatsException.Check(code, detail);
        return result;
    }

    /// <summary>Call upper_limit_f32.</summary>
    public static float UpperLimit(uint n, float cl)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        int code = Native.UpperLimitF32(n, cl, out float result, detail);
        PhysStatsException.Check(code, detail);
        return result;
    }

    /// <summary>Call lower_limit.</summary>
    public static double LowerLimit(uint n, double cl)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        int code = Native.LowerLimit(n, cl, out double result, detail);
        PhysStatsException.Check(code, detail);
        return result;
    }

    /// <summary>Call lower_limit_f32.</summary>
    public static float LowerLimit(uint n, float cl)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        int code = Native.LowerLimitF32(n, cl, out float result, detail);
        PhysStatsException.Check(code, detail);
        return result;
    }

    /// <summary>Call central_interval.</summary>
    public static Interval CentralInterval(uint n, double cl)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        Span<double> result = stackalloc double[2];
        int code = Native.CentralInterval(n, cl, result, detail);
        PhysStatsException.Check(code, detail);
        return new Interval(result[0], result[1]);
    }

    /// <summary>Call central_interval_f32.</summary>
    public static IntervalF32 CentralInterval(uint n, float cl)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        Span<float> result = stackalloc float[2];
        int code = Native.CentralIntervalF32(n, cl, result, detail);
        PhysStatsException.Check(code, detail);
        return new IntervalF32(result[0], result[1]);
    }

    /// <summary>Call onoff_p_bi.</summary>
    public static double OnoffPBi(uint nOn, uint nOff, double tau)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        int code = Native.OnoffPBi(nOn, nOff, tau, out double result, detail);
        PhysStatsException.Check(code, detail);
        return result;
    }

    /// <summary>Call onoff_p_bi_f32.</summary>
    public static float OnoffPBi(uint nOn, uint nOff, float tau)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        int code = Native.OnoffPBiF32(nOn, nOff, tau, out float result, detail);
        PhysStatsException.Check(code, detail);
        return result;
    }

    /// <summary>Call onoff_z_bi.</summary>
    public static double OnoffZBi(uint nOn, uint nOff, double tau)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        int code = Native.OnoffZBi(nOn, nOff, tau, out double result, detail);
        PhysStatsException.Check(code, detail);
        return result;
    }

    /// <summary>Call onoff_z_bi_f32.</summary>
    public static float OnoffZBi(uint nOn, uint nOff, float tau)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        int code = Native.OnoffZBiF32(nOn, nOff, tau, out float result, detail);
        PhysStatsException.Check(code, detail);
        return result;
    }

    /// <summary>Call fc_gauss_acceptance.</summary>
    public static Interval FcGaussAcceptance(double m, double cl)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        Span<double> result = stackalloc double[2];
        int code = Native.FcGaussAcceptance(m, cl, result, detail);
        PhysStatsException.Check(code, detail);
        return new Interval(result[0], result[1]);
    }

    /// <summary>Call fc_gauss_acceptance_f32.</summary>
    public static IntervalF32 FcGaussAcceptance(float m, float cl)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        Span<float> result = stackalloc float[2];
        int code = Native.FcGaussAcceptanceF32(m, cl, result, detail);
        PhysStatsException.Check(code, detail);
        return new IntervalF32(result[0], result[1]);
    }

    /// <summary>Call fc_gauss_interval.</summary>
    public static Interval FcGaussInterval(double x, double cl)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        Span<double> result = stackalloc double[2];
        int code = Native.FcGaussInterval(x, cl, result, detail);
        PhysStatsException.Check(code, detail);
        return new Interval(result[0], result[1]);
    }

    /// <summary>Call fc_gauss_interval_f32.</summary>
    public static IntervalF32 FcGaussInterval(float x, float cl)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        Span<float> result = stackalloc float[2];
        int code = Native.FcGaussIntervalF32(x, cl, result, detail);
        PhysStatsException.Check(code, detail);
        return new IntervalF32(result[0], result[1]);
    }

    /// <summary>Call fc_gauss_interval_sigma.</summary>
    public static Interval FcGaussIntervalSigma(double x, double sigma, double cl)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        Span<double> result = stackalloc double[2];
        int code = Native.FcGaussIntervalSigma(x, sigma, cl, result, detail);
        PhysStatsException.Check(code, detail);
        return new Interval(result[0], result[1]);
    }

    /// <summary>Call fc_gauss_interval_sigma_f32.</summary>
    public static IntervalF32 FcGaussIntervalSigma(float x, float sigma, float cl)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        Span<float> result = stackalloc float[2];
        int code = Native.FcGaussIntervalSigmaF32(x, sigma, cl, result, detail);
        PhysStatsException.Check(code, detail);
        return new IntervalF32(result[0], result[1]);
    }
}
