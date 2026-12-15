--  Copyright (c) 2026 Kevin J. Rice
with Ricemath_Fluid_Compressible;

generic
   type Real is digits <>;
   with package F is new Ricemath_Fluid_Compressible.Numerics (Real);
package Ricemath_Fanno_Inverse with SPARK_Mode => Off is
   --  IEEE arithmetic and elementary functions are outside SPARK proof.
   --  All inputs and outputs have no units; c = (gamma + 1)/2.
   --  Invalid_Input: gamma finite > 1 first, then value or ratio finite >= 0.
   --  All functions return No_Value for a nonfinite result.
   --  Solve 4*f*L*/D = value on Branch. f is the Fanning factor.
   --  No_Value: supersonic value >= (g+1)/(2*g)*ln((g+1)/(g-1))-1/g,
   --  or no finite root. No_Convergence: solver step limit. Zero gives one.
   function Fanno_Mach_From_Friction_Parameter
     (Gamma, Value : Real; Branch : Ricemath_Fluid_Compressible.Regime)
      return F.Result;
   --  Solve p0/p0* = A/A* = ratio on Branch. One gives Mach one.
   --  No_Value: ratio < 1 or no root. No_Convergence: solver step limit.
   function Fanno_Mach_From_Total_Pressure_Ratio
     (Gamma, Ratio : Real; Branch : Ricemath_Fluid_Compressible.Regime)
      return F.Result;
   --  M = sqrt((c/ratio - 1)*2/(gamma - 1)), ratio = T/T*.
   --  No_Value: ratio = 0 or ratio > c.
   function Fanno_Mach_From_Temperature_Ratio
     (Gamma, Ratio : Real) return F.Result;
   --  M = sqrt(2*c/(ratio^2*(1+sqrt(1+2*(gamma-1)*c/ratio^2)))), p/p*.
   --  No_Value: ratio = 0.
   function Fanno_Mach_From_Pressure_Ratio
     (Gamma, Ratio : Real) return F.Result;
end Ricemath_Fanno_Inverse;
