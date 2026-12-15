--  Copyright (c) 2026 Kevin J. Rice
with Ricemath_Fluid_Compressible;

generic
   type Real is digits <>;
   with package F is new Ricemath_Fluid_Compressible.Numerics (Real);
package Ricemath_Isentropic_Inverse with SPARK_Mode => Off is
   --  IEEE arithmetic and elementary functions are outside SPARK proof.
   --  All inputs and outputs have no units.
   --  Invalid_Input: gamma finite > 1 first, then ratio finite >= 0.
   --  No_Value: ratio < 1 or a nonfinite result.
   --  M = sqrt((ratio - 1)*2/(gamma - 1)), ratio = T0/T.
   function Isentropic_Mach_From_Temperature_Ratio
     (Gamma, Ratio : Real) return F.Result;
   --  M = sqrt(2/(gamma - 1)*expm1((gamma - 1)/gamma*ln(ratio))), p0/p.
   function Isentropic_Mach_From_Pressure_Ratio
     (Gamma, Ratio : Real) return F.Result;
   --  M = sqrt(2/(gamma - 1)*expm1((gamma - 1)*ln(ratio))), rho0/rho.
   function Isentropic_Mach_From_Density_Ratio
     (Gamma, Ratio : Real) return F.Result;
   --  Solve A/A* = ratio on Branch. One gives Mach one.
   --  No_Value: no finite root. No_Convergence: solver step limit.
   function Isentropic_Mach_From_Area_Ratio
     (Gamma, Ratio : Real; Branch : Ricemath_Fluid_Compressible.Regime)
      return F.Result;
end Ricemath_Isentropic_Inverse;
