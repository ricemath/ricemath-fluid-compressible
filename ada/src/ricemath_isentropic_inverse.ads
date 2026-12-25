--  Copyright (c) 2026 Kevin J. Rice
with Ricemath_Fluid_Compressible; use Ricemath_Fluid_Compressible;

generic
   type Real is digits <>;
   with package F is new Ricemath_Fluid_Compressible.Numerics (Real);
package Ricemath_Isentropic_Inverse with SPARK_Mode => Off is
   --  IEEE math is outside SPARK proof. Inputs and outputs have no units.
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
   --  Solve A/A* = ratio; one gives one. No_Convergence: solver step limit.
   function Isentropic_Mach_From_Area_Ratio
     (Gamma, Ratio : Real; Branch : Regime) return F.Result;
   --  Measured overloads: one measured number per input, in plain-call
   --  order. Without R the inputs are independent. The nominal value is the
   --  plain result. Std_dev errors name std_dev. Gradients come from
   --  extrapolated central differences of the plain call.
   function Isentropic_Mach_From_Temperature_Ratio
     (Gamma, Ratio : F.Measured) return F.Measured_Result;
   function Isentropic_Mach_From_Temperature_Ratio
     (Gamma, Ratio : F.Measured; R : F.Correlation) return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 2
       and then R'Length (2) = 2
       and then R'First (1) = 1
       and then R'First (2) = 1;
   function Isentropic_Mach_From_Pressure_Ratio
     (Gamma, Ratio : F.Measured) return F.Measured_Result;
   function Isentropic_Mach_From_Pressure_Ratio
     (Gamma, Ratio : F.Measured; R : F.Correlation) return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 2
       and then R'Length (2) = 2
       and then R'First (1) = 1
       and then R'First (2) = 1;
   function Isentropic_Mach_From_Density_Ratio
     (Gamma, Ratio : F.Measured) return F.Measured_Result;
   function Isentropic_Mach_From_Density_Ratio
     (Gamma, Ratio : F.Measured; R : F.Correlation) return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 2
       and then R'Length (2) = 2
       and then R'First (1) = 1
       and then R'First (2) = 1;
   function Isentropic_Mach_From_Area_Ratio
     (Gamma, Ratio : F.Measured; Branch : Regime) return F.Measured_Result;
   function Isentropic_Mach_From_Area_Ratio
     (Gamma, Ratio : F.Measured;
      Branch : Regime;
      R : F.Correlation) return F.Measured_Result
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
   function Isentropic_Mach_From_Temperature_Ratio
     (Gamma, Ratio : F.Measured) return F.Measured_Result;
   function Isentropic_Mach_From_Temperature_Ratio
     (Gamma, Ratio : F.Measured; R : F.Correlation) return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 2
       and then R'Length (2) = 2
       and then R'First (1) = 1
       and then R'First (2) = 1;
   function Isentropic_Mach_From_Pressure_Ratio
     (Gamma, Ratio : F.Measured) return F.Measured_Result;
   function Isentropic_Mach_From_Pressure_Ratio
     (Gamma, Ratio : F.Measured; R : F.Correlation) return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 2
       and then R'Length (2) = 2
       and then R'First (1) = 1
       and then R'First (2) = 1;
   function Isentropic_Mach_From_Density_Ratio
     (Gamma, Ratio : F.Measured) return F.Measured_Result;
   function Isentropic_Mach_From_Density_Ratio
     (Gamma, Ratio : F.Measured; R : F.Correlation) return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 2
       and then R'Length (2) = 2
       and then R'First (1) = 1
       and then R'First (2) = 1;
   function Isentropic_Mach_From_Area_Ratio
     (Gamma, Ratio : F.Measured; Branch : Regime) return F.Measured_Result;
   function Isentropic_Mach_From_Area_Ratio
     (Gamma, Ratio : F.Measured; Branch : Regime;
      R : F.Correlation) return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 2
       and then R'Length (2) = 2
       and then R'First (1) = 1
       and then R'First (2) = 1;
end Ricemath_Isentropic_Inverse;
