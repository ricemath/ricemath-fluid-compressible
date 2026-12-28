Imports System.Globalization
Imports System.IO
Imports System.Reflection
Imports RiceMath.FluidCompressible

' Calls the C# assembly from Visual Basic, one function for each form of the class.
Module Program
    Private Sub Check(condition As Boolean, message As String)
        If Not condition Then
            Throw New InvalidOperationException(message)
        End If
    End Sub

    Private Function FindRoot() As String
        Dim dir As String = Directory.GetCurrentDirectory()
        While dir IsNot Nothing AndAlso Not File.Exists(Path.Combine(dir, "capi/include/ricemath_fluid_compressible.h"))
            dir = Path.GetDirectoryName(dir)
        End While
        If dir Is Nothing Then
            Throw New InvalidOperationException("run the tests inside the repository")
        End If
        Return dir
    End Function

    Private Function Number(text As String) As Double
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

    ' The rows of one function of the replay data, split in columns.
    Private Function Rows(root As String, fileName As String, name As String) As List(Of String())
        Dim result As New List(Of String())
        For Each line As String In File.ReadLines(Path.Combine(root, "tests/fixtures", fileName))
            If line.StartsWith("#", StringComparison.Ordinal) OrElse String.IsNullOrWhiteSpace(line) Then
                Continue For
            End If
            Dim f As String() = line.Split(ControlChars.Tab)
            If f(0) = name Then
                result.Add(f)
            End If
        Next
        Return result
    End Function

    Private Function Bound(f As String(), eps As Double) As Double
        Return Number(f(9)) * eps * Number(f(8))
    End Function

    Private Sub NumbersOnly(root As String)
        Dim count As Integer = 0
        For Each f As String In New String() {"isentropic_pressure_ratio", "normal_shock_pressure_ratio"}.Select(Function(x) x)
            For Each row As String() In Rows(root, "values.tsv", f)
                If row(5) <> "-" Then
                    Continue For
                End If
                Dim gamma As Double = Number(row(1))
                Dim mach As Double = Number(row(3))
                Dim got As Double = If(f = "isentropic_pressure_ratio",
                    Compressible.IsentropicPressureRatio(gamma, mach),
                    Compressible.NormalShockPressureRatio(gamma, mach))
                Check(Math.Abs(got - Number(row(6))) <= Bound(row, Math.Pow(2.0, -52)), "double mismatch: " & f & " " & mach.ToString(CultureInfo.InvariantCulture))
                count += 1
            Next
        Next
        Check(count > 20, "too few double rows")
        Console.WriteLine($"numbers only: {count} rows")
    End Sub

    Private Sub SingleForm(root As String)
        Dim count As Integer = 0
        For Each row As String() In Rows(root, "values_f32.tsv", "isentropic_pressure_ratio")
            If row(5) <> "-" Then
                Continue For
            End If
            Dim got As Single = Compressible.IsentropicPressureRatio(CSng(Number(row(1))), CSng(Number(row(3))))
            Check(Math.Abs(CDbl(got) - Number(row(6))) <= Bound(row, Math.Pow(2.0, -23)), "single mismatch: " & row(3))
            count += 1
        Next
        Check(count > 20, "too few single rows")
        Console.WriteLine($"Single: {count} rows")
    End Sub

    Private Sub ArrayForm(root As String)
        Dim count As Integer = 0
        For Each row As String() In Rows(root, "values.tsv", "isentropic_pressure_ratio")
            If row(5) <> "-" Then
                Continue For
            End If
            Dim gamma As Double = Number(row(1))
            Dim mach As Double = Number(row(3))
            If Not Double.IsFinite(mach) OrElse Not Double.IsFinite(Number(row(6))) OrElse mach > 100.0 Then
                Continue For
            End If
            Dim result As Uncertain = Compressible.IsentropicPressureRatioPropagate(New Double() {gamma, mach}, New Double() {0.0, 0.0}, Nothing)
            Check(Math.Abs(result.Value - Number(row(6))) <= Bound(row, Math.Pow(2.0, -52)), "propagate mismatch: " & row(3))
            count += 1
        Next
        Check(count > 20, "too few array rows")
        Dim plain As Double() = Compressible.ShockPolarVelocity(1.4, 2.0, 0.9)
        Dim withError As Uncertain() = Compressible.ShockPolarVelocity(New Measured(1.4, 0.0), New Measured(2.0, 0.0), New Measured(0.9, 0.0))
        Check(plain.Length = 2 AndAlso withError.Length = 2, "result array length")
        Check(plain(0) = withError(0).Value AndAlso plain(1) = withError(1).Value, "array result differs from measured value")
        Console.WriteLine($"array: {count} rows and one array result")
    End Sub

    Private Sub RecordForm()
        Dim input As PipelineInput = PipelineInput.Create(0.6, 288.7, 10000.0, 0.3, 5000000.0, 3000000.0)
        Dim all As Double() = Compressible.PipelineFlowAll(input)
        Check(all.Length = 8, "pipeline result length")
        For formula As Integer = 0 To all.Length - 1
            Check(Compressible.PipelineFlow(formula, input) = all(formula), "pipeline formula " & formula.ToString(CultureInfo.InvariantCulture))
        Next
        Console.WriteLine("record: pipeline input and 8 formulas")
    End Sub

    Private Sub MeasuredForm(root As String)
        Dim row As String() = Rows(root, "values.tsv", "isentropic_pressure_ratio").First(Function(r) r(5) = "-" AndAlso Number(r(3)) = 2.0)
        Dim result As Uncertain = Compressible.IsentropicPressureRatio(Measured.Exact(Number(row(1))), New Measured(2.0, 0.02))
        Check(Math.Abs(result.Value - Number(row(6))) <= Bound(row, Math.Pow(2.0, -52)), "measured value")
        Check(result.IsAvailable AndAlso result.StdDev > 0.0 AndAlso Not Double.IsNaN(result.StdDev), "standard deviation")
        Console.WriteLine("measured: value and standard deviation")
    End Sub

    Private Sub Rejected(root As String)
        Dim count As Integer = 0
        For Each row As String() In Rows(root, "values.tsv", "isentropic_pressure_ratio")
            If Not row(5).StartsWith("InvalidInput:", StringComparison.Ordinal) Then
                Continue For
            End If
            Dim caught As FluidCompressibleException = Nothing
            Try
                Compressible.IsentropicPressureRatio(Number(row(1)), Number(row(3)))
            Catch ex As FluidCompressibleException
                caught = ex
            End Try
            Check(caught IsNot Nothing, "no exception: " & row(5))
            Check(caught.Kind = ErrorKind.InvalidInput AndAlso caught.Field = row(5).Substring(13), "wrong kind or field: " & row(5))
            count += 1
        Next
        Check(count > 0, "no rejected rows")
        Dim direct As FluidCompressibleException = Nothing
        Try
            Compressible.IsentropicTemperatureRatio(1.0, 2.0)
        Catch ex As FluidCompressibleException
            direct = ex
        End Try
        Check(direct IsNot Nothing AndAlso direct.Kind = ErrorKind.InvalidInput AndAlso direct.Field = "gamma", "gamma rejected")
        Check(Compressible.IsentropicTemperatureRatio(1.4, 0.0) = 1.0, "call after an error")
        Console.WriteLine($"rejected: {count} rows, kind and field")
    End Sub

    Private Sub PageNames(root As String)
        Dim page As String = File.ReadAllText(Path.Combine(root, "vb/README.md"))
        Dim api As Type = GetType(Compressible)
        Dim count As Integer = 0
        For Each line As String In page.Split(ControlChars.Lf)
            If line.StartsWith("### ", StringComparison.Ordinal) Then
                Dim name As String = line.Substring(4).Trim().Trim("`"c)
                Check(api.GetMember(name, BindingFlags.Public Or BindingFlags.Static).Length > 0, "page names a missing function: " & name)
                count += 1
            End If
        Next
        Check(count > 100, "the page names too few functions: " & count.ToString(CultureInfo.InvariantCulture))
        Console.WriteLine($"page: {count} function names exist")
    End Sub

    Function Main() As Integer
        Try
            Dim root As String = FindRoot()
            NumbersOnly(root)
            SingleForm(root)
            ArrayForm(root)
            RecordForm()
            MeasuredForm(root)
            Rejected(root)
            PageNames(root)
            Console.WriteLine("ALL VISUAL BASIC TESTS PASSED")
            Return 0
        Catch ex As Exception
            Console.Error.WriteLine("FAIL: " & ex.ToString())
            Return 1
        End Try
    End Function
End Module
