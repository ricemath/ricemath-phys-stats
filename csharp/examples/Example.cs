using System.Globalization;
using RiceMath.PhysStats;

Console.WriteLine("Normal upper tail at zero = " + PhysStats.NormalSf(0.0).ToString(CultureInfo.InvariantCulture));
var result = PhysStats.DiscoveryPValue(10, 3.2);
Console.WriteLine(string.Create(CultureInfo.InvariantCulture, $"p = {result.P:0.000000e+00}"));
Console.WriteLine(string.Create(CultureInfo.InvariantCulture, $"Z = {result.Z:0.0000}"));
try
{
    PhysStats.ZFromP(-1.0);
}
catch (PhysStatsException error)
{
    Console.WriteLine(error.Kind + ": " + error.Field);
}
