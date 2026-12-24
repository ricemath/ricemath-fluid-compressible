--  Copyright (c) 2026 Kevin J. Rice
with Ricemath_Fluid_Compressible;

generic
   type Real is digits <>;
   with package F is new Ricemath_Fluid_Compressible.Numerics (Real);
package Ricemath_Isentropic with SPARK_Mode => Off is
   --  Floating-point arithmetic and elementary functions need IEEE behavior.
   --  T0/T = 1 + q, q = ((gamma - 1) * mach) * mach / 2. No units.
   --  Invalid_Input: gamma finite > 1, then mach finite >= 0.
   --  No_Value: the result is not finite.
   function Isentropic_Temperature_Ratio (Gamma, Mach : Real) return F.Result;

   --  p0/p = exp(gamma / (gamma - 1) * ln_1p(q)). No units.
   --  q = ((gamma - 1) * mach) * mach / 2.
   --  Invalid_Input: gamma finite > 1, then mach finite >= 0.
   --  No_Value: the result is not finite.
   function Isentropic_Pressure_Ratio (Gamma, Mach : Real) return F.Result;

   --  rho0/rho = exp(ln_1p(q) / (gamma - 1)). No units.
   --  q = ((gamma - 1) * mach) * mach / 2.
   --  Invalid_Input: gamma finite > 1, then mach finite >= 0.
   --  No_Value: the result is not finite.
   function Isentropic_Density_Ratio (Gamma, Mach : Real) return F.Result;

   --  A/A* = exp(e * ln_1p(d) - ln(mach)). No units.
   --  d = (gamma - 1) * ((mach - 1) * (mach + 1)) / (gamma + 1).
   --  e = (gamma + 1) / ((gamma - 1) * 2).
   --  Invalid_Input: gamma finite > 1, then mach finite > 0.
   --  No_Value: the result is not finite.
   function Isentropic_Area_Ratio (Gamma, Mach : Real) return F.Result;

   --  Measured overloads: one measured number per input, in plain-call
   --  order. Without R the inputs are independent. The nominal value is the
   --  plain result. Std_dev errors name std_dev.
   function Isentropic_Temperature_Ratio
     (Gamma, Mach : F.Measured) return F.Measured_Result;
   function Isentropic_Temperature_Ratio
     (Gamma, Mach : F.Measured; R : F.Correlation) return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 2
       and then R'Length (2) = 2
       and then R'First (1) = 1
       and then R'First (2) = 1;
   function Isentropic_Pressure_Ratio
     (Gamma, Mach : F.Measured) return F.Measured_Result;
   function Isentropic_Pressure_Ratio
     (Gamma, Mach : F.Measured; R : F.Correlation) return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 2
       and then R'Length (2) = 2
       and then R'First (1) = 1
       and then R'First (2) = 1;
   function Isentropic_Density_Ratio
     (Gamma, Mach : F.Measured) return F.Measured_Result;
   function Isentropic_Density_Ratio
     (Gamma, Mach : F.Measured; R : F.Correlation) return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 2
       and then R'Length (2) = 2
       and then R'First (1) = 1
       and then R'First (2) = 1;
   function Isentropic_Area_Ratio
     (Gamma, Mach : F.Measured) return F.Measured_Result;
   function Isentropic_Area_Ratio
     (Gamma, Mach : F.Measured; R : F.Correlation) return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 2
       and then R'Length (2) = 2
       and then R'First (1) = 1
       and then R'First (2) = 1;
private
   function Half_Gamma_Minus_One_Mach_Squared (Gamma, Mach : Real) return Real;
end Ricemath_Isentropic;
