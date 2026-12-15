--  Copyright (c) 2026 Kevin J. Rice
with Ricemath_Fluid_Compressible;

generic
   type Real is digits <>;
   with package F is new Ricemath_Fluid_Compressible.Numerics (Real);
package Ricemath_Fanno with SPARK_Mode => Off is
   --  Floating-point arithmetic and elementary functions need IEEE behavior.
   --  T/T* = c / (1 + q). No units.
   --  c = (gamma + 1)/2; h = (gamma - 1)/2; q = h*mach^2; r = 1/mach^2.
   --  Invalid_Input: gamma finite > 1, then mach finite >= 0.
   --  No_Value: the result is not finite.
   function Fanno_Temperature_Ratio (Gamma, Mach : Real) return F.Result;

   --  p/p* = sqrt(c / (1 + q)) / mach. No units.
   --  c = (gamma + 1)/2; h = (gamma - 1)/2; q = h*mach^2; r = 1/mach^2.
   --  Invalid_Input: gamma finite > 1, then mach finite > 0.
   --  No_Value: the result is not finite.
   function Fanno_Pressure_Ratio (Gamma, Mach : Real) return F.Result;

   --  rho/rho* = sqrt((r + h) / c). No units.
   --  c = (gamma + 1)/2; h = (gamma - 1)/2; q = h*mach^2; r = 1/mach^2.
   --  Invalid_Input: gamma finite > 1, then mach finite > 0.
   --  No_Value: the result is not finite.
   function Fanno_Density_Ratio (Gamma, Mach : Real) return F.Result;

   --  V/V* = sqrt(c / (r + h)); zero at Mach zero. No units.
   --  c = (gamma + 1)/2; h = (gamma - 1)/2; q = h*mach^2; r = 1/mach^2.
   --  Invalid_Input: gamma finite > 1, then mach finite >= 0.
   --  No_Value: the result is not finite.
   function Fanno_Velocity_Ratio (Gamma, Mach : Real) return F.Result;

   --  p0/p0* = ((1 + q) / c)^((gamma + 1)/(2*(gamma - 1))) / mach. No units.
   --  c = (gamma + 1)/2; h = (gamma - 1)/2; q = h*mach^2; r = 1/mach^2.
   --  Invalid_Input: gamma finite > 1, then mach finite > 0.
   --  No_Value: the result is not finite.
   function Fanno_Total_Pressure_Ratio (Gamma, Mach : Real) return F.Result;

   --  4*f*L*/D = (1 - mach^2)/(gamma*mach^2)
   --  + (gamma + 1)/(2*gamma)*ln(c/(r + h)). No units.
   --  c = (gamma + 1)/2; h = (gamma - 1)/2; q = h*mach^2; r = 1/mach^2.
   --  Invalid_Input: gamma finite > 1, then mach finite > 0.
   --  No_Value: the result is not finite.
   --  f is the Fanning factor; L* is sonic length; D is hydraulic diameter.
   --  A logarithm remainder series avoids cancellation near Mach one.
   function Fanno_Friction_Parameter (Gamma, Mach : Real) return F.Result;

end Ricemath_Fanno;
