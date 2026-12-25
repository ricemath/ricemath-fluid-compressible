--  Copyright (c) 2026 Kevin J. Rice
with Ricemath_Fluid_Compressible; use Ricemath_Fluid_Compressible;

generic
   type Real is digits <>;
   with package F is new Ricemath_Fluid_Compressible.Numerics (Real);
package Ricemath_Fanno with SPARK_Mode => Off is
   --  Floating-point arithmetic and elementary functions need IEEE behavior.
   --  c = (gamma + 1)/2; h = (gamma - 1)/2; q = h*mach^2; r = 1/mach^2.
   --  Invalid_Input: gamma finite > 1 first, then finite mach as below.
   --  All ratios have no units.
   --  All functions return No_Value if the result is not finite.
   --  T/T* = c / (1 + q). Mach >= 0.
   function Fanno_Temperature_Ratio (Gamma, Mach : Real) return F.Result;
   --  p/p* = sqrt(c / (1 + q)) / mach. Mach > 0.
   function Fanno_Pressure_Ratio (Gamma, Mach : Real) return F.Result;
   --  rho/rho* = sqrt((r + h) / c). Mach > 0.
   function Fanno_Density_Ratio (Gamma, Mach : Real) return F.Result;
   --  V/V* = sqrt(c / (r + h)); zero at Mach zero. Mach >= 0.
   function Fanno_Velocity_Ratio (Gamma, Mach : Real) return F.Result;
   --  p0/p0* = ((1 + q) / c)^((gamma + 1)/(2*(gamma - 1))) / mach. No units.
   --  Invalid_Input: mach must be finite and > 0.
   function Fanno_Total_Pressure_Ratio (Gamma, Mach : Real) return F.Result;
   --  4*f*L*/D = (1 - mach^2)/(gamma*mach^2)
   --  + (gamma + 1)/(2*gamma)*ln(c/(r + h)). Mach > 0.
   --  f is the Fanning factor; L* is sonic length; D is hydraulic diameter.
   --  A logarithm remainder series avoids cancellation near Mach one.
   function Fanno_Friction_Parameter (Gamma, Mach : Real) return F.Result;
   --  Shared checked inverses; formulas are in the inverse package specs.
   type Inverse_Kind is
     (Friction, P0, Temp, Press, Total_T, Total_P, Total_Rho, Area);
   function Compute
     (G, R : Real; Op : Inverse_Kind; Branch : Regime := Subsonic)
      return F.Result;
   --  Shared result constructors and monotone solver.
   function Invalid (Name, Reason : String) return F.Result;
   function Value (X : Real) return F.Result;
   --  Fixed-bracket refinement shared by the oblique wave inverse.
   type Pair is array (Boolean) of Real;
   generic
      with function Evaluate (X : Real) return Real;
   function Refine (Target : Real; X : in out Pair; Y : Pair) return F.Result;
   generic
      with function Evaluate (X : Real) return Real;
   function Solve (Target : Real; Branch : Regime) return F.Result;
   --  Measured overloads: one measured number per input, in plain-call
   --  order. Without R the inputs are independent. The nominal value is the
   --  plain result. Std_dev errors name std_dev. Gradients come from
   --  extrapolated central differences of the plain call.
   function Fanno_Temperature_Ratio
     (Gamma, Mach : F.Measured) return F.Measured_Result;
   function Fanno_Temperature_Ratio
     (Gamma, Mach : F.Measured; R : F.Correlation) return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 2
       and then R'Length (2) = 2
       and then R'First (1) = 1
       and then R'First (2) = 1;
   function Fanno_Pressure_Ratio
     (Gamma, Mach : F.Measured) return F.Measured_Result;
   function Fanno_Pressure_Ratio
     (Gamma, Mach : F.Measured; R : F.Correlation) return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 2
       and then R'Length (2) = 2
       and then R'First (1) = 1
       and then R'First (2) = 1;
   function Fanno_Density_Ratio
     (Gamma, Mach : F.Measured) return F.Measured_Result;
   function Fanno_Density_Ratio
     (Gamma, Mach : F.Measured; R : F.Correlation) return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 2
       and then R'Length (2) = 2
       and then R'First (1) = 1
       and then R'First (2) = 1;
   function Fanno_Velocity_Ratio
     (Gamma, Mach : F.Measured) return F.Measured_Result;
   function Fanno_Velocity_Ratio
     (Gamma, Mach : F.Measured; R : F.Correlation) return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 2
       and then R'Length (2) = 2
       and then R'First (1) = 1
       and then R'First (2) = 1;
   function Fanno_Total_Pressure_Ratio
     (Gamma, Mach : F.Measured) return F.Measured_Result;
   function Fanno_Total_Pressure_Ratio
     (Gamma, Mach : F.Measured; R : F.Correlation) return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 2
       and then R'Length (2) = 2
       and then R'First (1) = 1
       and then R'First (2) = 1;
   function Fanno_Friction_Parameter
     (Gamma, Mach : F.Measured) return F.Measured_Result;
   function Fanno_Friction_Parameter
     (Gamma, Mach : F.Measured; R : F.Correlation) return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 2
       and then R'Length (2) = 2
       and then R'First (1) = 1
       and then R'First (2) = 1;
   --  Measured overloads: one measured number per input, in plain-call
   --  order. Without R the inputs are independent. The nominal value is the
   --  plain result. Std_dev errors name std_dev. Gradients come from
   --  extrapolated central differences of the plain call.
   function Fanno_Temperature_Ratio
     (Gamma, Mach : F.Measured) return F.Measured_Result;
   function Fanno_Temperature_Ratio
     (Gamma, Mach : F.Measured; R : F.Correlation) return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 2
       and then R'Length (2) = 2
       and then R'First (1) = 1
       and then R'First (2) = 1;
   function Fanno_Pressure_Ratio
     (Gamma, Mach : F.Measured) return F.Measured_Result;
   function Fanno_Pressure_Ratio
     (Gamma, Mach : F.Measured; R : F.Correlation) return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 2
       and then R'Length (2) = 2
       and then R'First (1) = 1
       and then R'First (2) = 1;
   function Fanno_Density_Ratio
     (Gamma, Mach : F.Measured) return F.Measured_Result;
   function Fanno_Density_Ratio
     (Gamma, Mach : F.Measured; R : F.Correlation) return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 2
       and then R'Length (2) = 2
       and then R'First (1) = 1
       and then R'First (2) = 1;
   function Fanno_Velocity_Ratio
     (Gamma, Mach : F.Measured) return F.Measured_Result;
   function Fanno_Velocity_Ratio
     (Gamma, Mach : F.Measured; R : F.Correlation) return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 2
       and then R'Length (2) = 2
       and then R'First (1) = 1
       and then R'First (2) = 1;
   function Fanno_Total_Pressure_Ratio
     (Gamma, Mach : F.Measured) return F.Measured_Result;
   function Fanno_Total_Pressure_Ratio
     (Gamma, Mach : F.Measured; R : F.Correlation) return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 2
       and then R'Length (2) = 2
       and then R'First (1) = 1
       and then R'First (2) = 1;
   function Fanno_Friction_Parameter
     (Gamma, Mach : F.Measured) return F.Measured_Result;
   function Fanno_Friction_Parameter
     (Gamma, Mach : F.Measured; R : F.Correlation) return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 2
       and then R'Length (2) = 2
       and then R'First (1) = 1
       and then R'First (2) = 1;
end Ricemath_Fanno;
