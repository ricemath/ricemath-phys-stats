// Binding of the count ratio and hardness ratio functions of the C header.
using System.Runtime.InteropServices;

namespace RiceMath.PhysStats;

/// <summary>The method of a ratio limit; the values are the method codes of the C library.</summary>
public enum RatioMethod
{
    /// <summary>Exact (Clopper-Pearson based) limits.</summary>
    Exact = 0,

    /// <summary>Wilson score limits.</summary>
    Wilson = 1,

    /// <summary>Bayesian limits; the priors are used.</summary>
    Bayes = 2,
}

/// <summary>Tells whether the limits of a ratio all exist.</summary>
public enum RatioKind
{
    /// <summary>Both limits exist.</summary>
    Ok = 0,

    /// <summary>The upper limit does not exist; it is null, never a large number.</summary>
    AbsentLimit = 1,
}

/// <summary>Limits of a ratio. Upper is null and Kind is AbsentLimit when no upper limit exists.</summary>
public readonly record struct RatioInterval(double Lower, double? Upper, RatioKind Kind);

/// <summary>Limits of a ratio, single precision. Upper is null when no upper limit exists.</summary>
public readonly record struct RatioIntervalF32(float Lower, float? Upper, RatioKind Kind);

internal static partial class Native
{
    internal const int AbsentLimitStatus = 6;

    [LibraryImport(Lib, EntryPoint = "rm_physstats_count_ratio_interval")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int CountRatioInterval(uint a, uint b, double exposureA, double exposureB, double cl, uint method, double priorA, double priorB, Span<double> result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_count_ratio_interval_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int CountRatioIntervalF32(uint a, uint b, float exposureA, float exposureB, float cl, uint method, float priorA, float priorB, Span<float> result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_hardness_ratio_interval")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int HardnessRatioInterval(uint hard, uint soft, double exposureHard, double exposureSoft, double cl, uint method, double priorA, double priorB, Span<double> result, Span<byte> detail);

    [LibraryImport(Lib, EntryPoint = "rm_physstats_hardness_ratio_interval_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int HardnessRatioIntervalF32(uint hard, uint soft, float exposureHard, float exposureSoft, float cl, uint method, float priorA, float priorB, Span<float> result, Span<byte> detail);
}

public static partial class PhysStats
{
    private static RatioInterval Ratio(int status, ReadOnlySpan<double> result, ReadOnlySpan<byte> detail)
    {
        if ((status & 0xFF) == Native.AbsentLimitStatus)
        {
            return new RatioInterval(result[0], null, RatioKind.AbsentLimit);
        }

        PhysStatsException.Check(status, detail);
        return new RatioInterval(result[0], result[1], RatioKind.Ok);
    }

    private static RatioIntervalF32 RatioF32(int status, ReadOnlySpan<float> result, ReadOnlySpan<byte> detail)
    {
        if ((status & 0xFF) == Native.AbsentLimitStatus)
        {
            return new RatioIntervalF32(result[0], null, RatioKind.AbsentLimit);
        }

        PhysStatsException.Check(status, detail);
        return new RatioIntervalF32(result[0], result[1], RatioKind.Ok);
    }

    /// <summary>Limits of the ratio of two counts. The upper limit is null, with kind AbsentLimit, when it does not exist.</summary>
    public static RatioInterval CountRatioInterval(uint a, uint b, double exposureA, double exposureB, double cl, RatioMethod method = RatioMethod.Exact, double priorA = 0.5, double priorB = 0.5)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        Span<double> result = stackalloc double[2];
        int status = Native.CountRatioInterval(a, b, exposureA, exposureB, cl, (uint)method, priorA, priorB, result, detail);
        return Ratio(status, result, detail);
    }

    /// <summary>Limits of the ratio of two counts, single precision.</summary>
    public static RatioIntervalF32 CountRatioInterval(uint a, uint b, float exposureA, float exposureB, float cl, RatioMethod method = RatioMethod.Exact, float priorA = 0.5f, float priorB = 0.5f)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        Span<float> result = stackalloc float[2];
        int status = Native.CountRatioIntervalF32(a, b, exposureA, exposureB, cl, (uint)method, priorA, priorB, result, detail);
        return RatioF32(status, result, detail);
    }

    /// <summary>Limits of the hardness ratio, inside [-1, 1]. No limit is absent, so Kind is Ok.</summary>
    public static RatioInterval HardnessRatioInterval(uint hard, uint soft, double exposureHard, double exposureSoft, double cl, RatioMethod method = RatioMethod.Exact, double priorA = 0.5, double priorB = 0.5)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        Span<double> result = stackalloc double[2];
        int status = Native.HardnessRatioInterval(hard, soft, exposureHard, exposureSoft, cl, (uint)method, priorA, priorB, result, detail);
        return Ratio(status, result, detail);
    }

    /// <summary>Limits of the hardness ratio, single precision.</summary>
    public static RatioIntervalF32 HardnessRatioInterval(uint hard, uint soft, float exposureHard, float exposureSoft, float cl, RatioMethod method = RatioMethod.Exact, float priorA = 0.5f, float priorB = 0.5f)
    {
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        Span<float> result = stackalloc float[2];
        int status = Native.HardnessRatioIntervalF32(hard, soft, exposureHard, exposureSoft, cl, (uint)method, priorA, priorB, result, detail);
        return RatioF32(status, result, detail);
    }
}
