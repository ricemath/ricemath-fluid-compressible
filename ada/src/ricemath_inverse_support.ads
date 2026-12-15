--  Copyright (c) 2026 Kevin J. Rice
with Ricemath_Fluid_Compressible;

generic
   type Real is digits <>;
   with package F is new Ricemath_Fluid_Compressible.Numerics (Real);
package Ricemath_Inverse_Support with SPARK_Mode => Off is
   --  IEEE arithmetic and elementary functions are outside SPARK proof.
   subtype Solve_Error is
     Ricemath_Fluid_Compressible.Error_Kind
       range Ricemath_Fluid_Compressible.No_Value
             .. Ricemath_Fluid_Compressible.No_Convergence;
   type Operation is
     (Friction,
      Total_Pressure,
      Temperature,
      Pressure,
      Stagnation_Temperature,
      Stagnation_Pressure,
      Stagnation_Density,
      Area);
   function Compute
     (Gamma, Ratio : Real;
      Op           : Operation;
      Branch       : Ricemath_Fluid_Compressible.Regime :=
        Ricemath_Fluid_Compressible.Subsonic) return F.Result;
end Ricemath_Inverse_Support;
