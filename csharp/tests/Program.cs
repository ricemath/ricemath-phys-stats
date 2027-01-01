using System.Diagnostics;
using System.Globalization;
using System.Reflection;
using System.Text.RegularExpressions;
using RiceMath.PhysStats;

// Console tests: the exit code is non-zero when a check fails. Run from the repository root.
if (args.Length > 0 && args[0] == "--probe")
{
    try
    {
        PhysStats.NormalSf(0.0);
        Console.WriteLine("loaded");
        return 0;
    }
    catch (Exception error) when (error is DllNotFoundException or TypeInitializationException)
    {
        Console.WriteLine(error.Message);
        return 3;
    }
}

int failures = 0;
void Check(bool ok, string message)
{
    if (!ok)
    {
        failures++;
        Console.Error.WriteLine("FAIL: " + message);
    }
}

double Number(string text) => text switch
{
    "nan" => double.NaN,
    "inf" => double.PositiveInfinity,
    "-inf" => double.NegativeInfinity,
    _ => double.Parse(text, CultureInfo.InvariantCulture),
};

// A row is one line of a replay file: name, case, args, index, error, oracle, scale, k, independent.
List<string[]> Rows(string file) => File.ReadAllLines(file)
    .Where(l => l.Length > 0 && !l.StartsWith('#') && !l.StartsWith("function\t", StringComparison.Ordinal))
    .Select(l => l.Split('\t')).ToList();

double[] Run(string[] c, bool f32)
{
    double[] a = c[2].Split(',').Select(Number).ToArray();
    return CallTable.Calls[c[0] + (f32 ? "_f32" : string.Empty)](a);
}

void Replay(bool f32)
{
    string path = "tests/fixtures/" + (f32 ? "cases_f32.tsv" : "cases.tsv");
    var rows = Rows(path);
    Check(rows.Count > 0, "no rows in " + path);
    double eps = f32 ? Math.Pow(2, -23) : Math.Pow(2, -52);
    foreach (var c in rows)
    {
        string at = $"{path}: {c[0]} {c[1]}[{c[3]}]";
        try
        {
            var result = Run(c, f32);
            if (c[4] != "-")
            {
                Check(false, at + " expected error " + c[4]);
                continue;
            }

            double got = result[int.Parse(c[3], CultureInfo.InvariantCulture)];
            double oracle = Number(c[5]);
            double bound = Number(c[7]) * eps * Number(c[6]);
            Check(Math.Abs(got - oracle) <= bound, $"{at} oracle={oracle:R} got={got:R} tolerance={bound:R}");
            if (c[8] != "-")
            {
                double other = Number(c[8]);
                Check(Math.Abs(got - other) <= bound + Math.Abs(other - oracle), at + " independent route");
            }
        }
        catch (PhysStatsException error)
        {
            string want = c[4];
            if (want.StartsWith("InvalidInput:", StringComparison.Ordinal))
            {
                Check(error.Kind == PhysStatsErrorKind.InvalidInput, at + " kind " + error.Kind);
                Check(error.Field == want["InvalidInput:".Length..], at + " field " + error.Field);
            }
            else
            {
                Check(want == "NoValue" && error.Kind == PhysStatsErrorKind.NoValue, at + " unexpected " + error.Message);
            }

            Check(error.Code != 0 && error.Reason.Length > 0 && error.Message.Contains(error.Kind.ToString(), StringComparison.Ordinal), at + " detail");
        }
    }

    Console.WriteLine($"C# {(f32 ? "f32" : "f64")} replay: {rows.Count} rows");
}

void Errors()
{
    var error = Assert(() => PhysStats.NormalSf(double.NaN));
    Check(error is not null && error.Kind == PhysStatsErrorKind.InvalidInput && error.Field == "z" && error.Position == 1, "normal_sf NaN");
    Check(error?.Reason.Length > 0 && error.Code != 0, "error detail text");
    Check(PhysStats.NormalSf(0.0) == 0.5, "call after an error");
    Check(PhysStats.Version().Length > 0, "version");
    Check(PhysStats.DiscoveryCount(3.0, 2.0) > 0, "discovery count");
}

PhysStatsException? Assert(Action call)
{
    try
    {
        call();
    }
    catch (PhysStatsException error)
    {
        return error;
    }

    return null;
}

void Threads()
{
    var rows = Rows("tests/fixtures/cases.tsv").Where(c => c[4] == "-").ToList();
    double[] baseline = rows.Select(c => Run(c, false)[int.Parse(c[3], CultureInfo.InvariantCulture)]).ToArray();
    var tasks = Enumerable.Range(0, 4).Select(_ => Task.Run(() =>
    {
        int bad = 0;
        for (int round = 0; round < 3; round++)
        {
            for (int i = 0; i < rows.Count; i++)
            {
                double got = Run(rows[i], false)[int.Parse(rows[i][3], CultureInfo.InvariantCulture)];
                if (!(got == baseline[i] || (double.IsNaN(got) && double.IsNaN(baseline[i]))))
                {
                    bad++;
                }
            }
        }

        return bad;
    })).ToArray();
    Task.WaitAll(tasks);
    Check(tasks.All(t => t.Result == 0), "4 threads disagree with the single thread");
    Console.WriteLine("C# 4 threads: " + rows.Count + " rows each");
}

// The forms of this language come with its own task; unknown names still require coverage.
bool DeferredNumberForm(string name, HashSet<string> names)
{
    foreach (string suffix in new[] { "_ratio", "_i64" })
    {
        if (name.EndsWith(suffix, StringComparison.Ordinal) && names.Contains(name[..^suffix.Length]))
        {
            return true;
        }
    }

    return false;
}

void Coverage()
{
    string header = File.ReadAllText("capi/include/ricemath_physstats.h");
    string page = File.ReadAllText("csharp/README.md");
    string tail = page.Contains("## C functions without a method", StringComparison.Ordinal)
        ? page.Split("## C functions without a method")[1].Split("\n## ")[0] : string.Empty;
    var listed = Regex.Matches(tail, @"`(rm_physstats_\w+)`").Select(m => m.Groups[1].Value).ToHashSet();
    var names = Regex.Matches(header, @"^\S.* \**(rm_physstats_\w+)\(", RegexOptions.Multiline).Select(m => m.Groups[1].Value).ToList();
    Check(names.Count >= 60, "header functions found: " + names.Count);
    var exports = names.ToHashSet();
    Check(DeferredNumberForm("rm_physstats_normal_sf_ratio", exports), "defer ratio form with a plain export");
    Check(DeferredNumberForm("rm_physstats_normal_sf_i64", exports), "defer integer form with a plain export");
    Check(!DeferredNumberForm("rm_physstats_unknown_ratio", exports), "unknown ratio needs coverage");
    Check(!DeferredNumberForm("rm_physstats_unknown_i64", exports), "unknown integer needs coverage");
    Check(!DeferredNumberForm("rm_physstats_count_ratio_interval", exports), "plain ratio function needs coverage");
    Check(!DeferredNumberForm("rm_physstats_normal_sf_f32", exports), "float form needs coverage");
    Check(!DeferredNumberForm("rm_physstats_normal_sf_ratio_extra", exports), "only a form ending is deferred");
    Check(!DeferredNumberForm("_ratio", exports), "empty plain name needs coverage");
    Check(page.Contains("the forms of this language come with its own task", StringComparison.Ordinal), "page explains deferred number forms");
    foreach (string name in names)
    {
        if (DeferredNumberForm(name, exports))
        {
            continue;
        }

        string baseName = Regex.Replace(name["rm_physstats_".Length..], "_f32$", string.Empty);
        string method = string.Concat(baseName.Split('_').Select(w => char.ToUpperInvariant(w[0]) + w[1..]));
        bool has = typeof(PhysStats).GetMethods(BindingFlags.Public | BindingFlags.Static).Any(m => m.Name == method);
        Check(has || listed.Contains(name), $"{name}: no method {method} and no reason in csharp/README.md");
    }

    foreach (string name in listed)
    {
        Check(names.Contains(name), name + " is listed in the page but not in the header");
    }
}

void Loader()
{
    string self = Assembly.GetExecutingAssembly().Location;
    bool packaged = Directory.Exists(Path.Combine(AppContext.BaseDirectory, "runtimes"));
    foreach (string? value in new[] { "/nonexistent/libricemath_phys_stats_capi.so", null })
    {
        var info = new ProcessStartInfo(Environment.ProcessPath!) { RedirectStandardOutput = true, UseShellExecute = false };
        info.ArgumentList.Add(self);
        info.ArgumentList.Add("--probe");
        info.Environment.Remove("RICEMATH_PHYS_STATS_LIB");
        info.Environment.Remove("LD_LIBRARY_PATH");
        if (value is not null)
        {
            info.Environment["RICEMATH_PHYS_STATS_LIB"] = value;
        }

        using var process = Process.Start(info)!;
        string text = process.StandardOutput.ReadToEnd();
        process.WaitForExit();
        if (packaged && value is null)
        {
            Check(process.ExitCode == 0 && text.Contains("loaded", StringComparison.Ordinal), "packaged library not found: " + text);
            continue;
        }

        Check(process.ExitCode == 3, "loader probe exit " + process.ExitCode + " " + text);
        Check(text.Contains("RICEMATH_PHYS_STATS_LIB", StringComparison.Ordinal) && text.Contains("ricemath_phys_stats_capi", StringComparison.Ordinal), "loader message: " + text);
    }

    Console.WriteLine("C# loader failure message ok");
}

Replay(false);
Replay(true);
Errors();
Threads();
Coverage();
Loader();
failures += UncertainTests.Run("tests/data/uncertain_reference.tsv");
failures += FractionCashTests.Run("tests/data/fraction_cash.tsv");
failures += RatioTests.Run("tests/data/count_ratio.tsv");
failures += ZBiFcGaussTests.Run("tests/data/z_bi_fc_gauss.tsv");
Console.WriteLine(failures == 0 ? "C# tests passed" : $"C# tests failed: {failures}");
return failures == 0 ? 0 : 1;
