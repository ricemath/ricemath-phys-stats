Imports System.Globalization
Imports RiceMath.PhysStats

Module Program
    Sub Main()
        Dim invariant = CultureInfo.InvariantCulture
        Console.WriteLine("Normal upper tail at zero = " & PhysStats.NormalSf(0.0).ToString(invariant))
        Dim result = PhysStats.DiscoveryPValue(10UI, 3.2)
        Console.WriteLine("p = " & result.P.ToString("0.000000e+00", invariant))
        Console.WriteLine("Z = " & result.Z.ToString("0.0000", invariant))
        Try
            PhysStats.ZFromP(-1.0)
        Catch ex As PhysStatsException
            Console.WriteLine(ex.Kind.ToString() & ": " & ex.Field)
        End Try
    End Sub
End Module
