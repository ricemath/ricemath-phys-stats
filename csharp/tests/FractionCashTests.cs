// Fraction, beta, Cash and W functions against tests/data/fraction_cash.tsv, with the tolerances of tests/fraction_cash.rs.
using System.Globalization;
using RiceMath.PhysStats;

internal static class FractionCashTests
{
    private static readonly Dictionary<string, double> Tolerance = new()
    {
        ["beta_cdf"] = 1e-9,
        ["beta_quantile"] = 1e-12,
        ["bayes"] = 1e-11,
        ["median"] = 1e-11,
        ["exact"] = 1e-10,
        ["wilson"] = 1e-10,
        ["cstat_expected"] = 1e-9,
        ["cash"] = 1e-13,
        ["cstat"] = 1e-13,
        ["wstat"] = 1e-12,
    };

    private static double D(string text) => double.Parse(text, CultureInfo.InvariantCulture);

    private static double[] Reals(string text) => text.Split(' ').Select(D).ToArray();

    private static uint[] Counts(string text) => text.Split(' ').Select(uint.Parse).ToArray();

    private static double[] Call(string name, string args)
    {
        string[] p = args.Split('|');
        switch (name)
        {
            case "beta_cdf": return new[] { PhysStats.BetaCdf(D(p[0]), D(p[1]), D(p[2])) };
            case "beta_quantile": return new[] { PhysStats.BetaQuantile(D(p[0]), D(p[1]), D(p[2])) };
            case "bayes":
                var b = PhysStats.FractionIntervalBayes(uint.Parse(p[0]), uint.Parse(p[1]), D(p[2]), D(p[3]), D(p[4]));
                return new[] { b.Lower, b.Upper };
            case "median": return new[] { PhysStats.FractionMedianBayes(uint.Parse(p[0]), uint.Parse(p[1]), D(p[2]), D(p[3])) };
            case "exact":
                var e = PhysStats.FractionIntervalExact(uint.Parse(p[0]), uint.Parse(p[1]), D(p[2]));
                return new[] { e.Lower, e.Upper };
            case "wilson":
                var w = PhysStats.FractionIntervalWilson(uint.Parse(p[0]), uint.Parse(p[1]), D(p[2]));
                return new[] { w.Lower, w.Upper };
            case "cash": return new[] { PhysStats.Cash(Counts(p[0]), Reals(p[1])) };
            case "cstat": return new[] { PhysStats.Cstat(Counts(p[0]), Reals(p[1])) };
            case "cstat_expected":
                var x = PhysStats.CstatExpected(Reals(args));
                return new[] { x.Lower, x.Upper };
            case "wstat": return new[] { PhysStats.Wstat(Counts(p[0]), Counts(p[1]), D(p[2]), Reals(p[3])) };
            default: throw new InvalidOperationException("unknown row " + name);
        }
    }

    internal static int Run(string path)
    {
        int bad = 0;
        int rows = 0;
        foreach (string line in File.ReadLines(path).Where(l => l.Length > 0 && l[0] != '#'))
        {
            string[] f = line.Split('\t');
            double[] got = Call(f[0], f[1]);
            double[] want = Reals(f[2]);
            rows++;
            for (int i = 0; i < want.Length; i++)
            {
                if (Math.Abs(got[i] - want[i]) > (Tolerance[f[0]] * Math.Abs(want[i])) + 1e-14)
                {
                    bad++;
                    Console.Error.WriteLine($"FAIL: {f[0]} {f[1]}: {got[i]} vs {want[i]}");
                }
            }
        }

        bad += Expect<PhysStatsException>(() => PhysStats.FractionIntervalExact(11, 10, 0.9), "k above n");
        bad += Expect<PhysStatsException>(() => PhysStats.Cash(new uint[] { 1, 2 }, new[] { 1.0, -1.0 }), "negative model");
        bad += Expect<ArgumentException>(() => PhysStats.Cstat(new uint[] { 1, 2 }, new[] { 1.0 }), "length mismatch");
        Console.WriteLine("C# fraction and cash: " + rows + " rows");
        return bad;
    }

    private static int Expect<T>(Action action, string what)
        where T : Exception
    {
        try
        {
            action();
        }
        catch (T)
        {
            return 0;
        }

        Console.Error.WriteLine("FAIL: no error for " + what);
        return 1;
    }
}
