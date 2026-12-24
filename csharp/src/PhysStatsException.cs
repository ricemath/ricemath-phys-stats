using System.Text;

namespace RiceMath.PhysStats;

/// <summary>The kind of an error of the native library.</summary>
public enum PhysStatsErrorKind
{
    /// <summary>No error.</summary>
    Ok = 0,

    /// <summary>An input broke a rule of the function.</summary>
    InvalidInput = 1,

    /// <summary>The function has no value for these inputs.</summary>
    NoValue = 2,

    /// <summary>A pointer was null.</summary>
    NullPointer = 3,

    /// <summary>The native library stopped a panic.</summary>
    Panic = 4,

    /// <summary>The native library gave a code that this binding does not know.</summary>
    UnknownError = 5,

    /// <summary>A standard deviation is negative, infinite or NaN.</summary>
    BadStdDev = 6,

    /// <summary>A correlation matrix is not valid.</summary>
    BadCorrelation = 7,

    /// <summary>An output has no valid uncertainty.</summary>
    Unavailable = 8,
}

/// <summary>The error of a call. It holds the kind and the fields of the native error detail.</summary>
public sealed class PhysStatsException : Exception
{
    internal const int DetailSize = 208;

    internal PhysStatsException(PhysStatsErrorKind kind, int code, int position, uint set, ulong expected, ulong found, ulong index, double expectedValue, double foundValue, string field, string reason)
        : base(Describe(kind, position, field, reason))
    {
        Kind = kind;
        Code = code;
        Position = position;
        Set = set;
        Expected = expected;
        Found = found;
        Index = index;
        ExpectedValue = expectedValue;
        FoundValue = foundValue;
        Field = field;
        Reason = reason;
    }

    /// <summary>Gets the error kind.</summary>
    public PhysStatsErrorKind Kind { get; }

    /// <summary>Gets the detail code of the native library.</summary>
    public int Code { get; }

    /// <summary>Gets the one-based position of the argument at fault, or zero.</summary>
    public int Position { get; }

    /// <summary>Gets the bit set that tells which number fields are filled (1, 2, 4, 8, 16 in the order expected, found, index, expected value, found value).</summary>
    public uint Set { get; }

    /// <summary>Gets the expected count.</summary>
    public ulong Expected { get; }

    /// <summary>Gets the count that was found.</summary>
    public ulong Found { get; }

    /// <summary>Gets the index at fault.</summary>
    public ulong Index { get; }

    /// <summary>Gets the expected number.</summary>
    public double ExpectedValue { get; }

    /// <summary>Gets the number that was found.</summary>
    public double FoundValue { get; }

    /// <summary>Gets the name of the input at fault.</summary>
    public string Field { get; }

    /// <summary>Gets the reason text.</summary>
    public string Reason { get; }

    internal static void Check(int status, ReadOnlySpan<byte> detail)
    {
        if (status == 0)
        {
            return;
        }

        int rawKind = status & 0xFF;
        var kind = rawKind is >= 1 and <= 8 ? (PhysStatsErrorKind)rawKind : PhysStatsErrorKind.UnknownError;
        uint set = BitConverter.ToUInt32(detail.Slice(4, 4));
        throw new PhysStatsException(
            kind,
            BitConverter.ToInt32(detail.Slice(0, 4)),
            status >> 8,
            set,
            BitConverter.ToUInt64(detail.Slice(8, 8)),
            BitConverter.ToUInt64(detail.Slice(16, 8)),
            BitConverter.ToUInt64(detail.Slice(24, 8)),
            BitConverter.ToDouble(detail.Slice(32, 8)),
            BitConverter.ToDouble(detail.Slice(40, 8)),
            Text(detail.Slice(48, 32)),
            Text(detail.Slice(80, 128)));
    }

    private static string Text(ReadOnlySpan<byte> bytes)
    {
        int end = bytes.IndexOf((byte)0);
        return Encoding.UTF8.GetString(end < 0 ? bytes : bytes.Slice(0, end));
    }

    private static string Describe(PhysStatsErrorKind kind, int position, string field, string reason) =>
        $"{kind}: argument {position} '{field}': {reason}";
}
