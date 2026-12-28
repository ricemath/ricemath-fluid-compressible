Imports RiceMath.FluidCompressible

Module Example
    Sub Main()
        Console.WriteLine(Compressible.IsentropicTemperatureRatio(1.4, 0.0))
        Console.WriteLine(Compressible.NormalShockPressureRatio(1.4, 2.0))
        Dim measured As Uncertain = Compressible.IsentropicTemperatureRatio(Measured.Exact(1.4), New Measured(2.0, 0.1))
        Console.WriteLine($"value {measured.Value}, standard deviation {measured.StdDev}")
        Try
            Compressible.IsentropicTemperatureRatio(1.0, 2.0)
        Catch ex As FluidCompressibleException
            Console.WriteLine($"{ex.Kind} {ex.Field}")
        End Try
    End Sub
End Module
