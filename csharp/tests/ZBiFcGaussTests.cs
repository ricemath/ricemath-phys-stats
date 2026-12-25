using System.Globalization;
using RiceMath.PhysStats;

// Replay of tests/data/z_bi_fc_gauss.tsv through the on/off binomial and Gaussian Feldman-Cousins functions.
internal static class ZBiFcGaussTests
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

        bool Near(double got, double want) => Math.Abs(got - want) <= 1e-10 * Math.Max(1.0, Math.Abs(want));
        double[] Numbers(string text, char separator) => text
            .Split(separator, StringSplitOptions.RemoveEmptyEntries)
            .Select(v => double.Parse(v, CultureInfo.InvariantCulture)).ToArray();

        foreach (string line in File.ReadAllLines(table).Where(l => l.Length > 0 && !l.StartsWith('#')))
        {
            string[] f = line.Split('\t');
            double[] a = Numbers(f[1], '|');
            double[] v = Numbers(f[2], ' ');
            if (f[0] == "zbi")
            {
                uint nOn = (uint)a[0], nOff = (uint)a[1];
                Check(Math.Abs(PhysStats.OnoffPBi(nOn, nOff, a[2]) - v[0]) <= 1e-11 * Math.Abs(v[0]), "onoff_p_bi " + f[1]);
                if (nOn == 0)
                {
                    try
                    {
                        PhysStats.OnoffZBi(nOn, nOff, a[2]);
                        Check(false, "onoff_z_bi n_on 0 must throw");
                    }
                    catch (PhysStatsException error)
                    {
                        Check(error.Kind == PhysStatsErrorKind.NoValue, "onoff_z_bi n_on 0 kind");
                    }
                }
                else
                {
                    Check(Math.Abs(PhysStats.OnoffZBi(nOn, nOff, a[2]) - v[1]) <= 1e-11 * Math.Max(1.0, Math.Abs(v[1])), "onoff_z_bi " + f[1]);
                }
            }
            else if (f[0] == "fcacc")
            {
                Interval r = PhysStats.FcGaussAcceptance(a[0], a[1]);
                Check(Near(r.Lower, v[0]) && Near(r.Upper, v[1]), "fc_gauss_acceptance " + f[1]);
                IntervalF32 r32 = PhysStats.FcGaussAcceptance((float)a[0], (float)a[1]);
                Check(float.IsFinite(r32.Upper), "fc_gauss_acceptance_f32 " + f[1]);
            }
            else if (f[0] == "fcint")
            {
                Interval r = PhysStats.FcGaussInterval(a[0], a[1]);
                Check(Near(r.Lower, v[0]) && Near(r.Upper, v[1]), "fc_gauss_interval " + f[1]);
                Interval s = PhysStats.FcGaussIntervalSigma(2 * a[0], 2.0, a[1]);
                Check(Near(s.Upper, 2 * r.Upper), "fc_gauss_interval_sigma " + f[1]);
                IntervalF32 r32 = PhysStats.FcGaussInterval((float)a[0], (float)a[1]);
                Check(float.IsFinite(r32.Upper), "fc_gauss_interval_f32 " + f[1]);
            }
        }

        void Throws(Action call, string message)
        {
            try
            {
                call();
                Check(false, message + " must throw");
            }
            catch (PhysStatsException error)
            {
                Check(error.Kind == PhysStatsErrorKind.InvalidInput, message + " kind");
            }
        }

        Throws(() => PhysStats.OnoffPBi(3, 3, 0.0), "onoff_p_bi tau 0");
        Throws(() => PhysStats.FcGaussInterval(1.0, 2.0), "fc_gauss_interval cl 2");
        Throws(() => PhysStats.FcGaussIntervalSigma(1.0, 0.0, 0.9), "fc_gauss_interval_sigma sigma 0");
        return failures;
    }
}
