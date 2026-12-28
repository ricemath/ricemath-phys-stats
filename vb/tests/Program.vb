Imports System.Globalization
Imports System.IO
Imports System.Reflection
Imports System.Text.RegularExpressions
Imports RiceMath.PhysStats

' Test program for Visual Basic: one function of each form of the C# class, replayed against the
' data of the C# tests. The exit code is not 0 when a check fails. Run from the repository root.
Module Program
    Private failures As Integer

    Private Sub Check(ok As Boolean, message As String)
        If Not ok Then
            failures += 1
            Console.Error.WriteLine("FAIL: " & message)
        End If
    End Sub

    Private Function Num(text As String) As Double
        Select Case text
            Case "nan"
                Return Double.NaN
            Case "inf"
                Return Double.PositiveInfinity
            Case "-inf"
                Return Double.NegativeInfinity
            Case Else
                Return Double.Parse(text, CultureInfo.InvariantCulture)
        End Select
    End Function

    Private Function Reals(text As String, separator As Char) As Double()
        Return text.Split(separator).Select(AddressOf Num).ToArray()
    End Function

    Private Function Counts(text As String) As UInteger()
        Return text.Split(" "c).Select(Function(t) UInteger.Parse(t, CultureInfo.InvariantCulture)).ToArray()
    End Function

    Private Function Rows(path As String, name As String) As List(Of String())
        Dim list As New List(Of String())
        For Each line In File.ReadAllLines(path)
            If line.Length > 0 AndAlso line(0) <> "#"c Then
                Dim f = line.Split(vbTab(0))
                If f(0) = name Then
                    list.Add(f)
                End If
            End If
        Next
        Return list
    End Function

    Private Sub CheckError(error1 As PhysStatsException, want As String, at As String)
        If want.StartsWith("InvalidInput:", StringComparison.Ordinal) Then
            Check(error1.Kind = PhysStatsErrorKind.InvalidInput, at & " kind " & error1.Kind.ToString())
            Check(error1.Field = want.Substring("InvalidInput:".Length), at & " field " & error1.Field)
        Else
            Check(want = "NoValue" AndAlso error1.Kind = PhysStatsErrorKind.NoValue, at & " unexpected " & error1.Message)
        End If
    End Sub

    ' Form: numbers only (Double in, Double out) and a record result (PValueZ).
    Private Function CallDouble(name As String, a As Double()) As Double()
        Select Case name
            Case "normal_sf"
                Return {PhysStats.NormalSf(a(0))}
            Case "z_from_p"
                Return {PhysStats.ZFromP(a(0))}
            Case "p_value_from_q"
                Dim r = PhysStats.PValueFromQ(a(0))
                Return {r.P, r.Z}
            Case "discovery_p_value"
                Dim r = PhysStats.DiscoveryPValue(CUInt(a(0)), a(1))
                Return {r.P, r.Z}
            Case Else
                Throw New InvalidOperationException("unknown function " & name)
        End Select
    End Function

    ' Form: Single in, Single out.
    Private Function CallSingle(name As String, a As Double()) As Double()
        Select Case name
            Case "normal_sf"
                Return {CDbl(PhysStats.NormalSf(CSng(a(0))))}
            Case "z_from_p"
                Return {CDbl(PhysStats.ZFromP(CSng(a(0))))}
            Case Else
                Throw New InvalidOperationException("unknown function " & name)
        End Select
    End Function

    Private Sub Replay(label As String, path As String, name As String, single1 As Boolean)
        Dim table = Rows(path, If(single1, name & "_f32", name))
        Check(table.Count > 0, "no rows for " & name & " in " & path)
        Dim eps = Math.Pow(2, If(single1, -23, -52))
        For Each c In table
            Dim at = path & ": " & c(0) & " " & c(1) & "[" & c(3) & "]"
            Dim args = Reals(c(2).Replace("_", ",").Split(","c).Last(), ","c)
            If c(2).Contains("_") Then args = Reals(c(2).Split("_"c).Last(), ","c)
            Try
                Dim result = If(single1, CallSingle(name, args), CallDouble(name, args))
                If c(4) <> "-" Then
                    Check(False, at & " expected error " & c(4))
                    Continue For
                End If
                Dim got = result(Integer.Parse(c(3), CultureInfo.InvariantCulture))
                Dim oracle = Num(c(5))
                Dim bound = Num(c(7)) * eps * Num(c(6))
                Check(Math.Abs(got - oracle) <= bound, at & " oracle=" & oracle.ToString("R", CultureInfo.InvariantCulture) & " got=" & got.ToString("R", CultureInfo.InvariantCulture))
            Catch ex As PhysStatsException
                CheckError(ex, c(4), at)
            End Try
        Next
        Console.WriteLine("Visual Basic " & label & ": " & table.Count.ToString(CultureInfo.InvariantCulture) & " rows")
    End Sub

    ' Form: array (ReadOnlySpan) with counts.
    Private Sub ReplayArray()
        Dim total = 0
        For Each name In {"cash", "cstat"}
            Dim table = Rows("tests/data/fraction_cash.tsv", name)
            Check(table.Count > 0, "no " & name & " rows")
            For Each f In table
                Dim p = f(1).Split("|"c)
                Dim want = Num(f(2))
                Dim model = Reals(p(1), " "c)
                Dim got = If(name = "cash", PhysStats.Cash(Counts(p(0)), model), PhysStats.Cstat(Counts(p(0)), model))
                Check(Math.Abs(got - want) <= 1.0E-13 * Math.Abs(want) + 1.0E-14, name & " " & f(1) & " got " & got.ToString("R", CultureInfo.InvariantCulture))
                total += 1
            Next
        Next
        Console.WriteLine("Visual Basic array: " & total.ToString(CultureInfo.InvariantCulture) & " rows")
    End Sub

    ' Form: measured number with a standard deviation.
    Private Sub ReplayMeasured()
        Dim table = Rows("tests/data/uncertain_reference.tsv", "asimov_discovery_z")
        Check(table.Count > 0, "no asimov_discovery_z rows")
        For Each f In table
            Dim v = Reals(f(2), ";"c)
            Dim d = v.Select(Function(x) If(x = 0.0, 0.0, 0.01 * Math.Abs(x))).ToArray()
            Dim got = PhysStats.AsimovDiscoveryZ(New Measured(v(0), d(0)), New Measured(v(1), d(1)))
            Dim want = Num(f(3))
            Check(Math.Abs(got.Value - want) <= 1.0E-9 * Math.Max(1.0, Math.Abs(want)), "value " & f(2))
            Dim g = Reals(f(4), ";"c)
            Dim variance = 0.0
            For i = 0 To 1
                Check(Math.Abs(got.Gradient(i) - g(i)) <= 1.0E-6 * Math.Max(1.0, Math.Abs(g(i))), "gradient " & i.ToString(CultureInfo.InvariantCulture) & " " & f(2))
                variance += g(i) * g(i) * d(i) * d(i)
            Next
            If got.Warnings.Count = 0 Then
                Check(Math.Abs(got.StdDev - Math.Sqrt(variance)) <= 1.0E-6 * Math.Max(1.0E-12, Math.Sqrt(variance)), "std dev " & f(2))
            End If
            Check(BitConverter.DoubleToInt64Bits(got.Value) = BitConverter.DoubleToInt64Bits(PhysStats.AsimovDiscoveryZ(v(0), v(1))), "plain bits " & f(2))
        Next
        Console.WriteLine("Visual Basic measured: " & table.Count.ToString(CultureInfo.InvariantCulture) & " rows")
    End Sub

    ' Form: rejected input; the exception has the kind and the field.
    Private Sub RejectedInput()
        Dim caught As PhysStatsException = Nothing
        Try
            PhysStats.ZFromP(-1.0)
        Catch ex As PhysStatsException
            caught = ex
        End Try
        Check(caught IsNot Nothing, "ZFromP(-1) did not throw")
        If caught IsNot Nothing Then
            Check(caught.Kind = PhysStatsErrorKind.InvalidInput, "kind " & caught.Kind.ToString())
            Check(caught.Field = "p", "field " & caught.Field)
            Check(caught.Reason.Length > 0 AndAlso caught.Code <> 0, "reason and code")
        End If
        Check(PhysStats.NormalSf(0.0) = 0.5, "call after an error")
        Console.WriteLine("Visual Basic rejected input ok")
    End Sub

    ' Each function name on the page exists in the assembly.
    Private Sub PageNames()
        Dim page = File.ReadAllText("vb/README.md")
        Dim methods = GetType(PhysStats).GetMethods(BindingFlags.Public Or BindingFlags.Static).Select(Function(m) m.Name).ToHashSet()
        Dim names = Regex.Matches(page, "^### (\w+)\s*$", RegexOptions.Multiline).Select(Function(m) m.Groups(1).Value).ToList()
        Check(names.Count >= 40, "function sections on the page: " & names.Count.ToString(CultureInfo.InvariantCulture))
        For Each name In names
            Check(methods.Contains(name), "page names " & name & ", the assembly has no such method")
        Next
        Console.WriteLine("Visual Basic page names: " & names.Count.ToString(CultureInfo.InvariantCulture))
    End Sub

    Function Main() As Integer
        Replay("numbers", "tests/fixtures/cases.tsv", "normal_sf", False)
        Replay("numbers", "tests/fixtures/cases.tsv", "z_from_p", False)
        Replay("Single", "tests/fixtures/cases_f32.tsv", "normal_sf", True)
        Replay("record", "tests/fixtures/cases.tsv", "p_value_from_q", False)
        Replay("record", "tests/fixtures/cases.tsv", "discovery_p_value", False)
        ReplayArray()
        ReplayMeasured()
        RejectedInput()
        PageNames()
        Console.WriteLine(If(failures = 0, "Visual Basic tests passed", "Visual Basic tests failed: " & failures.ToString(CultureInfo.InvariantCulture)))
        Return If(failures = 0, 0, 1)
    End Function
End Module
