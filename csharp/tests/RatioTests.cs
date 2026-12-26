// Count ratio and hardness ratio against tests/data/count_ratio.tsv.
using System.Globalization;
using RiceMath.PhysStats;

internal static class RatioTests
{
    private static double D(string text) => double.Parse(text, CultureInfo.InvariantCulture);

    private static bool Close(double got, double want, double tolerance) => Math.Abs(got - want) <= tolerance * (1 + Math.Abs(want));

    private static RatioMethod Method(string name) => name switch
    {
        "exact" => RatioMethod.Exact,
        "wilson" => RatioMethod.Wilson,
        _ => RatioMethod.Bayes,
    };

    internal static int Run(string path)
    {
        int failures = 0;
        int rows = 0;
        void Fail(string text)
        {
            failures++;
            Console.Error.WriteLine("ratio: " + text);
        }

        foreach (string line in File.ReadAllLines(path).Where(l => l.Length > 0 && !l.StartsWith('#')))
        {
            string[] f = line.Split('\t');
            string[] a = f[1].Split('|');
            string[] want = f[2].Split(' ');
            double p1 = a.Length > 6 ? D(a[6]) : 0.5;
            double p2 = a.Length > 7 ? D(a[7]) : 0.5;
            uint n1 = uint.Parse(a[0], CultureInfo.InvariantCulture);
            uint n2 = uint.Parse(a[1], CultureInfo.InvariantCulture);
            var got = f[0] == "ratio"
                ? PhysStats.CountRatioInterval(n1, n2, D(a[2]), D(a[3]), D(a[4]), Method(a[5]), p1, p2)
                : PhysStats.HardnessRatioInterval(n1, n2, D(a[2]), D(a[3]), D(a[4]), Method(a[5]), p1, p2);
            if (!Close(got.Lower, D(want[0]), 1e-9))
            {
                Fail(line + " lower " + got.Lower);
            }

            if (want[1] == "none")
            {
                if (got.Upper is not null || got.Kind != RatioKind.AbsentLimit)
                {
                    Fail(line + " upper must be null with AbsentLimit");
                }
            }
            else if (got.Upper is null || got.Kind != RatioKind.Ok || !Close(got.Upper.Value, D(want[1]), 1e-9))
            {
                Fail(line + " upper " + got.Upper);
            }

            rows++;
        }

        var single = PhysStats.CountRatioInterval(5u, 0u, 1f, 1f, 0.9f);
        if (single.Upper is not null || single.Kind != RatioKind.AbsentLimit)
        {
            Fail("single precision absent limit");
        }

        try
        {
            PhysStats.CountRatioInterval(5u, 2u, 1.0, 1.0, 1.5);
            Fail("cl 1.5 must throw");
        }
        catch (PhysStatsException e) when (e.Kind == PhysStatsErrorKind.InvalidInput)
        {
        }

        Console.WriteLine("C# ratio rows: " + rows);
        return failures + (rows > 10 ? 0 : 1);
    }
}
