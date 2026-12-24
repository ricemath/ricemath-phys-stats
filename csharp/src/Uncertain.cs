using System.Collections.Concurrent;
using System.Runtime.InteropServices;
using System.Text;

namespace RiceMath.PhysStats;

/// <summary>An input number with its standard deviation. The standard deviation is checked.</summary>
/// <param name="Value">The measured value.</param>
/// <param name="StdDev">The standard deviation: finite and not negative. It has the unit of the value.</param>
public readonly record struct Measured(double Value, double StdDev)
{
    /// <summary>Gets the standard deviation; a negative, infinite or NaN number throws.</summary>
    public double StdDev { get; init; } = Check(StdDev);

    /// <summary>Make an exact number, with standard deviation 0.</summary>
    /// <param name="x">The value.</param>
    /// <returns>The measured number.</returns>
    public static Measured Exact(double x) => new(x, 0.0);

    private static double Check(double stdDev)
    {
        if (!(double.IsFinite(stdDev) && stdDev >= 0.0))
        {
            throw new PhysStatsException(PhysStatsErrorKind.BadStdDev, (int)PhysStatsErrorKind.BadStdDev, 0, 2, 0, 0, 0, 0.0, stdDev, "std_dev", "std_dev is negative, infinite or NaN");
        }

        return stdDev;
    }
}

/// <summary>A warning that names an input.</summary>
/// <param name="Kind">The kind, today <c>near_limit</c>.</param>
/// <param name="Input">The name of the input.</param>
public sealed record UncertainWarning(string Kind, string Input)
{
    /// <inheritdoc/>
    public override string ToString() => Kind + ": " + Input;
}

/// <summary>A result with its standard deviation, its gradient and its warnings.</summary>
/// <param name="Value">The value; it has the same bits as the plain result.</param>
/// <param name="StdDev">The standard deviation.</param>
/// <param name="Gradient">The partial derivatives with respect to the real inputs, in plain order.</param>
/// <param name="Warnings">The warnings; empty when none.</param>
public sealed record UncertainResult(double Value, double StdDev, IReadOnlyList<double> Gradient, IReadOnlyList<UncertainWarning> Warnings)
{
    /// <summary>Show the value, the standard deviation, the gradient and the warnings.</summary>
    /// <returns>The text.</returns>
    public override string ToString()
    {
        var text = new StringBuilder();
        text.Append(FormattableString.Invariant($"{Value:R} +/- {StdDev:R} gradient=[{string.Join(", ", Gradient.Select(g => g.ToString("R", System.Globalization.CultureInfo.InvariantCulture)))}]"));
        foreach (var warning in Warnings)
        {
            text.Append(" (warning: ").Append(warning).Append(')');
        }

        return text.ToString();
    }
}

/// <summary>One output of a function: a result, or an output that is unavailable with its reason.</summary>
public sealed class UncertainOutput
{
    private readonly UncertainResult? result;

    private UncertainOutput(string name, UncertainResult? result, string reason)
    {
        Name = name;
        this.result = result;
        Reason = reason;
    }

    /// <summary>Gets the output name.</summary>
    public string Name { get; }

    /// <summary>Gets the reason when the output is unavailable; empty otherwise.</summary>
    public string Reason { get; }

    /// <summary>Gets a value that tells whether the output has a result.</summary>
    public bool IsAvailable => result is not null;

    /// <summary>Read the result.</summary>
    /// <returns>The result.</returns>
    /// <exception cref="PhysStatsException">The kind is Unavailable when the output has no valid uncertainty; the reason says why.</exception>
    public UncertainResult Get() => result ??
        throw new PhysStatsException(PhysStatsErrorKind.Unavailable, (int)PhysStatsErrorKind.Unavailable, 0, 0, 0, 0, 0, 0.0, 0.0, Name, Reason);

    /// <inheritdoc/>
    public override string ToString() => result is null ? $"{Name}: unavailable: {Reason}" : $"{Name}: {result}";

    internal static UncertainOutput Available(string name, UncertainResult result) => new(name, result, string.Empty);

    internal static UncertainOutput Unavailable(string name, string reason) => new(name, null, reason);
}

internal static unsafe class Propagator
{
    private const int OutSize = 24;
    private static readonly ConcurrentDictionary<string, IntPtr> Exports = new();
    private static IntPtr handle;

    private static IntPtr Export(string symbol)
    {
        return Exports.GetOrAdd(symbol, name =>
        {
            Loader.Install();
            if (handle == IntPtr.Zero)
            {
                handle = NativeLibrary.Load(Native.Lib, typeof(Propagator).Assembly, null);
            }

            return NativeLibrary.GetExport(handle, name);
        });
    }

    internal static IReadOnlyList<UncertainOutput> Run(string name, uint[] counts, string[] inputs, string[] outputs, ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation)
    {
        int n = inputs.Length;
        int m = outputs.Length;
        if (values.Length != n || stdDevs.Length != n)
        {
            throw new ArgumentException($"{name}: values and stdDevs need {n} entries");
        }

        if (!correlation.IsEmpty && correlation.Length != n * n)
        {
            throw new ArgumentException($"{name}: correlation needs {n * n} entries (row-major, {n} by {n})");
        }

        foreach (double s in stdDevs)
        {
            _ = new Measured(0.0, s);
        }

        IntPtr fn = Export("rm_phys_stats_" + name + "_propagate");
        Span<byte> outBuffer = stackalloc byte[OutSize * m];
        Span<double> gradient = stackalloc double[m * n];
        Span<byte> detail = stackalloc byte[PhysStatsException.DetailSize];
        int code;
        fixed (double* v = values)
        fixed (double* sd = stdDevs)
        fixed (double* corr = correlation)
        fixed (byte* o = outBuffer)
        fixed (double* g = gradient)
        fixed (byte* d = detail)
        {
            double* c = correlation.IsEmpty ? null : corr;
            code = counts.Length switch
            {
                0 => ((delegate* unmanaged[Cdecl]<double*, double*, double*, byte*, double*, byte*, int>)fn)(v, sd, c, o, g, d),
                1 => ((delegate* unmanaged[Cdecl]<uint, double*, double*, double*, byte*, double*, byte*, int>)fn)(counts[0], v, sd, c, o, g, d),
                _ => ((delegate* unmanaged[Cdecl]<uint, uint, double*, double*, double*, byte*, double*, byte*, int>)fn)(counts[0], counts[1], v, sd, c, o, g, d),
            };
        }

        PhysStatsException.Check(code, detail);
        var list = new List<UncertainOutput>(m);
        for (int row = 0; row < m; row++)
        {
            ReadOnlySpan<byte> item = outBuffer.Slice(row * OutSize, OutSize);
            int note = BitConverter.ToInt32(item.Slice(16, 4));
            int kind = note & 255;
            if (kind == 2)
            {
                list.Add(UncertainOutput.Unavailable(outputs[row], NoteText(note)));
                continue;
            }

            var warnings = new List<UncertainWarning>();
            int position = note >> 8;
            if (kind == 1 && position >= 1 && position <= n)
            {
                warnings.Add(new UncertainWarning("near_limit", inputs[position - 1]));
            }

            list.Add(UncertainOutput.Available(outputs[row], new UncertainResult(
                BitConverter.ToDouble(item.Slice(0, 8)),
                BitConverter.ToDouble(item.Slice(8, 8)),
                gradient.Slice(row * n, n).ToArray(),
                warnings)));
        }

        return list;
    }

    private static string NoteText(int note)
    {
        var text = ((delegate* unmanaged[Cdecl]<int, byte*>)Export("rm_phys_stats_note_text"))(note);
        return Marshal.PtrToStringUTF8((IntPtr)text) ?? string.Empty;
    }
}
