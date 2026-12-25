// Binding of the fraction, beta, Cash and W functions of the C header.
using System.Runtime.InteropServices;

namespace RiceMath.PhysStats;

internal static partial class Native
{
    [LibraryImport(Lib, EntryPoint = "rm_physstats_beta_cdf")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int BetaCdf(double x, double a, double b, out double result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_beta_cdf_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int BetaCdfF32(float x, float a, float b, out float result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_beta_quantile")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int BetaQuantile(double p, double a, double b, out double result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_beta_quantile_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int BetaQuantileF32(float p, float a, float b, out float result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_fraction_interval_bayes")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int FractionIntervalBayes(uint k, uint n, double cl, double priorA, double priorB, Span<double> result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_fraction_interval_bayes_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int FractionIntervalBayesF32(uint k, uint n, float cl, float priorA, float priorB, Span<float> result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_fraction_median_bayes")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int FractionMedianBayes(uint k, uint n, double priorA, double priorB, out double result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_fraction_median_bayes_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int FractionMedianBayesF32(uint k, uint n, float priorA, float priorB, out float result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_fraction_interval_exact")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int FractionIntervalExact(uint k, uint n, double cl, Span<double> result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_fraction_interval_exact_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int FractionIntervalExactF32(uint k, uint n, float cl, Span<float> result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_fraction_interval_wilson")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int FractionIntervalWilson(uint k, uint n, double cl, Span<double> result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_fraction_interval_wilson_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int FractionIntervalWilsonF32(uint k, uint n, float cl, Span<float> result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_cash")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int Cash(ReadOnlySpan<uint> counts, ReadOnlySpan<double> model, nuint len, out double result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_cash_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int CashF32(ReadOnlySpan<uint> counts, ReadOnlySpan<float> model, nuint len, out float result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_cstat")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int Cstat(ReadOnlySpan<uint> counts, ReadOnlySpan<double> model, nuint len, out double result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_cstat_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int CstatF32(ReadOnlySpan<uint> counts, ReadOnlySpan<float> model, nuint len, out float result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_cstat_expected")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int CstatExpected(ReadOnlySpan<double> model, nuint len, Span<double> result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_cstat_expected_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int CstatExpectedF32(ReadOnlySpan<float> model, nuint len, Span<float> result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_wstat")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int Wstat(ReadOnlySpan<uint> onCounts, ReadOnlySpan<uint> offCounts, ReadOnlySpan<double> modelSignal, nuint len, double tau, out double result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_wstat_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int WstatF32(ReadOnlySpan<uint> onCounts, ReadOnlySpan<uint> offCounts, ReadOnlySpan<float> modelSignal, nuint len, float tau, out float result, Span<byte> detail);
}

public static partial class PhysStats
{
    private static void SameLength(int first, int second)
    {
        if (first != second)
        {
            throw new ArgumentException("the arrays must have the same length");
        }
    }

    /// <summary>Regularized incomplete beta function I_x(a, b).</summary>
    public static double BetaCdf(double x, double a, double b)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        PhysStatsException.Check(Native.BetaCdf(x, a, b, out double result, detail), detail);
        return result;
    }

    /// <summary>Regularized incomplete beta function I_x(a, b), single precision.</summary>
    public static float BetaCdf(float x, float a, float b)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        PhysStatsException.Check(Native.BetaCdfF32(x, a, b, out float result, detail), detail);
        return result;
    }

    /// <summary>Inverse of the regularized incomplete beta function.</summary>
    public static double BetaQuantile(double p, double a, double b)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        PhysStatsException.Check(Native.BetaQuantile(p, a, b, out double result, detail), detail);
        return result;
    }

    /// <summary>Inverse of the regularized incomplete beta function, single precision.</summary>
    public static float BetaQuantile(float p, float a, float b)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        PhysStatsException.Check(Native.BetaQuantileF32(p, a, b, out float result, detail), detail);
        return result;
    }

    /// <summary>Central Bayesian interval of the fraction k/n; the prior is Beta(priorA, priorB).</summary>
    public static Interval FractionIntervalBayes(uint k, uint n, double cl, double priorA = 1.0, double priorB = 1.0)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        Span<double> result = stackalloc double[2];
        PhysStatsException.Check(Native.FractionIntervalBayes(k, n, cl, priorA, priorB, result, detail), detail);
        return new Interval(result[0], result[1]);
    }

    /// <summary>Central Bayesian interval of the fraction k/n, single precision.</summary>
    public static IntervalF32 FractionIntervalBayes(uint k, uint n, float cl, float priorA = 1.0f, float priorB = 1.0f)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        Span<float> result = stackalloc float[2];
        PhysStatsException.Check(Native.FractionIntervalBayesF32(k, n, cl, priorA, priorB, result, detail), detail);
        return new IntervalF32(result[0], result[1]);
    }

    /// <summary>Median of the Bayesian posterior of the fraction k/n.</summary>
    public static double FractionMedianBayes(uint k, uint n, double priorA = 1.0, double priorB = 1.0)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        PhysStatsException.Check(Native.FractionMedianBayes(k, n, priorA, priorB, out double result, detail), detail);
        return result;
    }

    /// <summary>Median of the Bayesian posterior of the fraction k/n, single precision.</summary>
    public static float FractionMedianBayes(uint k, uint n, float priorA = 1.0f, float priorB = 1.0f)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        PhysStatsException.Check(Native.FractionMedianBayesF32(k, n, priorA, priorB, out float result, detail), detail);
        return result;
    }

    /// <summary>Exact (Clopper-Pearson) interval of the fraction k/n.</summary>
    public static Interval FractionIntervalExact(uint k, uint n, double cl)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        Span<double> result = stackalloc double[2];
        PhysStatsException.Check(Native.FractionIntervalExact(k, n, cl, result, detail), detail);
        return new Interval(result[0], result[1]);
    }

    /// <summary>Exact (Clopper-Pearson) interval of the fraction k/n, single precision.</summary>
    public static IntervalF32 FractionIntervalExact(uint k, uint n, float cl)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        Span<float> result = stackalloc float[2];
        PhysStatsException.Check(Native.FractionIntervalExactF32(k, n, cl, result, detail), detail);
        return new IntervalF32(result[0], result[1]);
    }

    /// <summary>Wilson score interval of the fraction k/n.</summary>
    public static Interval FractionIntervalWilson(uint k, uint n, double cl)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        Span<double> result = stackalloc double[2];
        PhysStatsException.Check(Native.FractionIntervalWilson(k, n, cl, result, detail), detail);
        return new Interval(result[0], result[1]);
    }

    /// <summary>Wilson score interval of the fraction k/n, single precision.</summary>
    public static IntervalF32 FractionIntervalWilson(uint k, uint n, float cl)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        Span<float> result = stackalloc float[2];
        PhysStatsException.Check(Native.FractionIntervalWilsonF32(k, n, cl, result, detail), detail);
        return new IntervalF32(result[0], result[1]);
    }

    /// <summary>Cash statistic of the counts against the model; both arrays have the same length.</summary>
    public static double Cash(ReadOnlySpan<uint> counts, ReadOnlySpan<double> model)
    {
        SameLength(counts.Length, model.Length);
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        PhysStatsException.Check(Native.Cash(counts, model, (nuint)counts.Length, out double result, detail), detail);
        return result;
    }

    /// <summary>Cash statistic, single precision.</summary>
    public static float Cash(ReadOnlySpan<uint> counts, ReadOnlySpan<float> model)
    {
        SameLength(counts.Length, model.Length);
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        PhysStatsException.Check(Native.CashF32(counts, model, (nuint)counts.Length, out float result, detail), detail);
        return result;
    }

    /// <summary>C statistic (Cash minus the saturated term) of the counts against the model.</summary>
    public static double Cstat(ReadOnlySpan<uint> counts, ReadOnlySpan<double> model)
    {
        SameLength(counts.Length, model.Length);
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        PhysStatsException.Check(Native.Cstat(counts, model, (nuint)counts.Length, out double result, detail), detail);
        return result;
    }

    /// <summary>C statistic, single precision.</summary>
    public static float Cstat(ReadOnlySpan<uint> counts, ReadOnlySpan<float> model)
    {
        SameLength(counts.Length, model.Length);
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        PhysStatsException.Check(Native.CstatF32(counts, model, (nuint)counts.Length, out float result, detail), detail);
        return result;
    }

    /// <summary>Expected value (Lower) and standard deviation (Upper) of the C statistic for the model.</summary>
    public static Interval CstatExpected(ReadOnlySpan<double> model)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        Span<double> result = stackalloc double[2];
        PhysStatsException.Check(Native.CstatExpected(model, (nuint)model.Length, result, detail), detail);
        return new Interval(result[0], result[1]);
    }

    /// <summary>Expected value and standard deviation of the C statistic, single precision.</summary>
    public static IntervalF32 CstatExpected(ReadOnlySpan<float> model)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        Span<float> result = stackalloc float[2];
        PhysStatsException.Check(Native.CstatExpectedF32(model, (nuint)model.Length, result, detail), detail);
        return new IntervalF32(result[0], result[1]);
    }

    /// <summary>W statistic of on and off counts with the on/off exposure ratio tau.</summary>
    public static double Wstat(ReadOnlySpan<uint> onCounts, ReadOnlySpan<uint> offCounts, double tau, ReadOnlySpan<double> modelSignal)
    {
        SameLength(onCounts.Length, offCounts.Length);
        SameLength(onCounts.Length, modelSignal.Length);
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        PhysStatsException.Check(Native.Wstat(onCounts, offCounts, modelSignal, (nuint)onCounts.Length, tau, out double result, detail), detail);
        return result;
    }

    /// <summary>W statistic, single precision.</summary>
    public static float Wstat(ReadOnlySpan<uint> onCounts, ReadOnlySpan<uint> offCounts, float tau, ReadOnlySpan<float> modelSignal)
    {
        SameLength(onCounts.Length, offCounts.Length);
        SameLength(onCounts.Length, modelSignal.Length);
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        PhysStatsException.Check(Native.WstatF32(onCounts, offCounts, modelSignal, (nuint)onCounts.Length, tau, out float result, detail), detail);
        return result;
    }
}
