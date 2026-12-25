using System.Globalization;
using System.Reflection;
using RiceMath.PhysStats;

// Tests of the uncertainty overloads. Run from the repository root; Program.cs calls Run.
internal static class UncertainTests
{
    internal static int Run(string table)
    {
        int failures = 0;
        void Check(bool ok, string message)
        {
            if (!ok)
            {
                failures++;
                Console.Error.WriteLine("FAIL: " + message);
            }
        }

        Plain(Check);
        Replay(table, Check);
        Correlated(Check);
        Warnings(Check);
        Errors(Check);
        Page(Check);
        Console.WriteLine("C# uncertainty tests done");
        return failures;
    }

    private static string Pascal(string snake) =>
        string.Concat(snake.Split('_').Select(w => char.ToUpperInvariant(w[0]) + w[1..]));

    private static void Plain(Action<bool, string> check)
    {
        // These calls compile with no cast: no overload is ambiguous.
        double d = PhysStats.NormalSf(0.5);
        float f = PhysStats.NormalSf(0.5f);
        double c = PhysStats.PoissonCdf(4u, 3.0);
        float cf = PhysStats.PoissonCdf(4u, 3.0f);
        double z = PhysStats.AsimovDiscoveryZ(10.0, 100.0);
        float zf = PhysStats.AsimovDiscoveryZ(10.0f, 100.0f);
        var interval = PhysStats.CentralInterval(5u, 0.9);
        var intervalF = PhysStats.CentralInterval(5u, 0.9f);
        check(d > 0 && f > 0 && c > 0 && cf > 0 && z > 0 && zf > 0, "plain calls give values");
        check(interval.Lower <= interval.Upper && intervalF.Lower <= intervalF.Upper, "plain interval calls");
        check(BitConverter.DoubleToInt64Bits(PhysStats.NormalSf(Measured.Exact(0.5)).Value) == BitConverter.DoubleToInt64Bits(d), "uncertain value has the plain bits");
        check(BitConverter.DoubleToInt64Bits(PhysStats.AsimovDiscoveryZ(new Measured(10.0, 1.0), new Measured(100.0, 5.0)).Value) == BitConverter.DoubleToInt64Bits(z), "uncertain Asimov value has the plain bits");
    }

    private static void Replay(string table, Action<bool, string> check)
    {
        var methods = typeof(PhysStats).GetMethods(BindingFlags.Public | BindingFlags.Static);
        int rows = 0;
        foreach (string line in File.ReadAllLines(table))
        {
            if (line.StartsWith('#') || string.IsNullOrWhiteSpace(line))
            {
                continue;
            }

            string[] f = line.Split('\t');
            string name = f[0];
            if (name.EndsWith("_f32", StringComparison.Ordinal))
            {
                continue;
            }

            string method = Pascal(name);
            string[] parts = f[1].Split(':');
            double[] values = f[2].Split(';').Select(t => double.Parse(t, CultureInfo.InvariantCulture)).ToArray();
            int reals = values.Length;
            double[] devs = values.Select(v => v == 0.0 ? 0.0 : 0.01 * Math.Abs(v)).ToArray();
            var measuredMethod = methods.Single(m => m.Name == method && m.GetParameters().Length > 0 && m.GetParameters()[^1].ParameterType == typeof(Measured));
            int counts = measuredMethod.GetParameters().Length - reals;
            var propagateMethod = methods.Single(m => m.Name == method + "Propagate");
            var plainMethod = methods.Single(m => m.Name == method && m.GetParameters().Length == counts + reals && m.GetParameters()[^1].ParameterType == typeof(double));
            object[] head = parts.Take(counts).Select(p => (object)uint.Parse(p, CultureInfo.InvariantCulture)).ToArray();
            int output = parts.Length > counts ? int.Parse(parts[counts], CultureInfo.InvariantCulture) : 0;

            object plain = plainMethod.Invoke(null, head.Concat(values.Select(v => (object)v)).ToArray())!;
            double[] plainValues = plain is double pd
                ? new[] { pd }
                : plain.GetType().GetProperties().Select(p => Convert.ToDouble(p.GetValue(plain), CultureInfo.InvariantCulture)).ToArray();

            object viaMeasured = measuredMethod.Invoke(null, head.Concat(values.Select((v, i) => (object)new Measured(v, devs[i]))).ToArray())!;
            var got = viaMeasured is UncertainResult single ? single : ((IReadOnlyList<UncertainOutput>)viaMeasured)[output].Get();
            check(propagateMethod.GetParameters().Length == counts + 3, $"{name}: Propagate takes spans");
            check(BitConverter.DoubleToInt64Bits(got.Value) == BitConverter.DoubleToInt64Bits(plainValues[output]), $"{name}: nominal bits");
            double expected = double.Parse(f[3], CultureInfo.InvariantCulture);
            check(Math.Abs(got.Value - expected) <= 1e-9 * Math.Max(1.0, Math.Abs(expected)), $"{name}: value {got.Value} vs {expected}");
            string[] gradText = f[4].Split(';');
            double variance = 0.0;
            for (int i = 0; i < reals; i++)
            {
                double g = double.Parse(gradText[i], CultureInfo.InvariantCulture);
                check(Math.Abs(got.Gradient[i] - g) <= 1e-6 * Math.Max(1.0, Math.Abs(g)), $"{name}: gradient {i}");
                variance += g * g * devs[i] * devs[i];
            }

            if (got.Warnings.Count == 0)
            {
                check(Math.Abs(got.StdDev - Math.Sqrt(variance)) <= 1e-6 * Math.Max(1e-12, Math.Sqrt(variance)), $"{name}: std_dev {got.StdDev} vs {Math.Sqrt(variance)}");
            }

            rows++;
        }

        check(rows > 50, "reference rows replayed: " + rows);
        Console.WriteLine("C# uncertainty replay: " + rows + " rows");
    }

    private static void Correlated(Action<bool, string> check)
    {
        double[] v = { 10.0, 100.0 };
        double[] u = { 2.0, 5.0 };
        foreach (double r in new[] { 0.0, 0.6, -0.4 })
        {
            var got = PhysStats.AsimovDiscoveryZPropagate(v, u, new[] { 1.0, r, r, 1.0 });
            var g = got.Gradient;
            double variance = (g[0] * g[0] * u[0] * u[0]) + (g[1] * g[1] * u[1] * u[1]) + (2 * g[0] * g[1] * u[0] * u[1] * r);
            check(Math.Abs(got.StdDev - Math.Sqrt(variance)) <= 1e-12 * Math.Sqrt(variance), "variance for r=" + r);
        }

        var none = PhysStats.AsimovDiscoveryZPropagate(v, u);
        check(none.StdDev == PhysStats.AsimovDiscoveryZPropagate(v, u, new[] { 1.0, 0.0, 0.0, 1.0 }).StdDev, "identity is the default");
        var exact = PhysStats.AsimovDiscoveryZ(Measured.Exact(10.0), Measured.Exact(100.0));
        check(exact.StdDev == 0.0 && exact.Warnings.Count == 0, "all exact gives zero std_dev");
        check(PhysStats.PoissonCdf(4u, Measured.Exact(3.0)).StdDev == 0.0, "count function with exact mean");
        var parts = PhysStats.PValueFromQ(new Measured(4.0, 0.1));
        check(parts.Count == 2 && parts[0].IsAvailable && parts[0].Name == "p", "two outputs");
    }

    private static void Warnings(Action<bool, string> check)
    {
        var near = PhysStats.AsimovDiscoveryZ(new Measured(0.5, 0.4), new Measured(100.0, 1.0));
        check(near.Warnings.Count == 1 && near.Warnings[0].Input == "s" && near.ToString().Contains("near_limit: s", StringComparison.Ordinal), "near_limit names the input: " + near);
        check(PhysStats.AsimovDiscoveryZ(new Measured(10.0, 1.0), new Measured(100.0, 1.0)).Warnings.Count == 0, "no warning inside the range");
    }

    private static void Errors(Action<bool, string> check)
    {
        foreach (double bad in new[] { -1.0, double.NaN, double.PositiveInfinity })
        {
            try
            {
                _ = new Measured(1.0, bad);
                check(false, "bad std_dev accepted: " + bad);
            }
            catch (PhysStatsException error)
            {
                check(error.Kind == PhysStatsErrorKind.BadStdDev && error.Field == "std_dev", "bad std_dev kind");
            }
        }

        try
        {
            PhysStats.AsimovDiscoveryZPropagate(new[] { 10.0, 100.0 }, new[] { 0.0, double.NaN });
            check(false, "NaN std_dev in an array accepted");
        }
        catch (PhysStatsException error)
        {
            check(error.Kind == PhysStatsErrorKind.BadStdDev, "array std_dev kind");
        }

        try
        {
            PhysStats.AsimovDiscoveryZ(new Measured(-1.0, 0.1), new Measured(100.0, 1.0));
            check(false, "nominal value out of range accepted");
        }
        catch (PhysStatsException error)
        {
            check(error.Kind == PhysStatsErrorKind.InvalidInput, "nominal out of range is an error");
        }

        try
        {
            PhysStats.AsimovDiscoveryZPropagate(new[] { 10.0, 100.0 }, new[] { 1.0, 1.0 }, new[] { 1.0, 2.0, 2.0, 1.0 });
            check(false, "bad correlation accepted");
        }
        catch (PhysStatsException error)
        {
            check(error.Kind == PhysStatsErrorKind.BadCorrelation, "bad correlation kind " + error.Kind);
        }

        try
        {
            PhysStats.AsimovDiscoveryZPropagate(new[] { 10.0 }, new[] { 1.0 });
            check(false, "short array accepted");
        }
        catch (ArgumentException)
        {
            check(true, "short array");
        }
    }

    // The README shows these calls and their output; each line of the page must equal the output of the call.
    private static void Page(Action<bool, string> check)
    {
        var lines = new List<string>
        {
            "p = " + PhysStats.PoissonSf(10, 3.2).ToString("0.000000", CultureInfo.InvariantCulture),
        };
        var r = PhysStats.PoissonSf(10, new Measured(3.2, 0.3));
        lines.Add(string.Create(CultureInfo.InvariantCulture, $"p = {r.Value:0.000000} +/- {r.StdDev:0.000000}"));
        var warned = PhysStats.AsimovDiscoveryZ(new Measured(0.5, 0.4), new Measured(100.0, 1.0));
        lines.Add(string.Create(CultureInfo.InvariantCulture, $"Z = {warned.Value:0.0000} +/- {warned.StdDev:0.0000}"));
        lines.Add(string.Join("; ", warned.Warnings.Select(w => w.ToString())));
        string page = File.ReadAllText("csharp/README.md");
        string block = page.Split("## Numbers with an uncertainty")[1].Split("\n## ")[0];
        foreach (string line in lines)
        {
            check(block.Contains(line, StringComparison.Ordinal), "README line missing or different: " + line);
        }
    }
}
