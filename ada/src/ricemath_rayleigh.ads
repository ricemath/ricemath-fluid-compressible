--  Copyright (c) 2026 Kevin J. Rice
with Ricemath_Fluid_Compressible; use Ricemath_Fluid_Compressible;

generic
   type Real is digits <>;
   with package F is new Ricemath_Fluid_Compressible.Numerics (Real);
package Ricemath_Rayleigh with SPARK_Mode => Off is
   --  Floating-point arithmetic and elementary functions need IEEE behavior.
   --  Rayleigh flow: frictionless duct with heat addition. No units.
   --  Invalid_Input: gamma finite > 1 first, then finite mach as below.
   --  All functions return No_Value if the result is not finite.
   --  p/p* = (gamma + 1) / (1 + gamma*mach^2). Mach >= 0.
   function Rayleigh_Pressure_Ratio (Gamma, Mach : Real) return F.Result;
   --  T/T* = ((gamma + 1) / (1/mach + gamma*mach))^2. Mach >= 0.
   function Rayleigh_Temperature_Ratio (Gamma, Mach : Real) return F.Result;
   --  rho/rho* = (1/mach^2 + gamma) / (gamma + 1). Mach > 0.
   function Rayleigh_Density_Ratio (Gamma, Mach : Real) return F.Result;
   --  V/V* = (gamma + 1) / (1/mach^2 + gamma). Mach >= 0.
   function Rayleigh_Velocity_Ratio (Gamma, Mach : Real) return F.Result;
   --  T0/T0* = 2*(gamma+1)*mach^2*(1 + q) / (1 + gamma*mach^2)^2 for
   --  mach <= 1, with q = (gamma-1)/2*mach^2; a form in 1/mach^2 above 1.
   function Rayleigh_Total_Temperature_Ratio
     (Gamma, Mach : Real) return F.Result;
   --  p0/p0* = exp(gamma/(gamma-1)*ln_1p((gamma-1)*(mach^2-1)/(gamma+1))
   --  + ln(p/p*)). Mach >= 0.
   function Rayleigh_Total_Pressure_Ratio (Gamma, Mach : Real) return F.Result;
   --  Measured overloads of the functions above: one measured number per
   --  input, in plain-call order; the nominal value is the plain result.
   function Rayleigh_Pressure_Ratio
     (Gamma, Mach : F.Measured) return F.Measured_Result;
   function Rayleigh_Pressure_Ratio
     (Gamma, Mach : F.Measured; R : F.Correlation)
      return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 2
       and then R'Length (2) = 2
       and then R'First (1) = 1
       and then R'First (2) = 1;
   function Rayleigh_Temperature_Ratio
     (Gamma, Mach : F.Measured) return F.Measured_Result;
   function Rayleigh_Temperature_Ratio
     (Gamma, Mach : F.Measured; R : F.Correlation)
      return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 2
       and then R'Length (2) = 2
       and then R'First (1) = 1
       and then R'First (2) = 1;
   function Rayleigh_Density_Ratio
     (Gamma, Mach : F.Measured) return F.Measured_Result;
   function Rayleigh_Density_Ratio
     (Gamma, Mach : F.Measured; R : F.Correlation)
      return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 2
       and then R'Length (2) = 2
       and then R'First (1) = 1
       and then R'First (2) = 1;
   function Rayleigh_Velocity_Ratio
     (Gamma, Mach : F.Measured) return F.Measured_Result;
   function Rayleigh_Velocity_Ratio
     (Gamma, Mach : F.Measured; R : F.Correlation)
      return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 2
       and then R'Length (2) = 2
       and then R'First (1) = 1
       and then R'First (2) = 1;
   function Rayleigh_Total_Temperature_Ratio
     (Gamma, Mach : F.Measured) return F.Measured_Result;
   function Rayleigh_Total_Temperature_Ratio
     (Gamma, Mach : F.Measured; R : F.Correlation)
      return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 2
       and then R'Length (2) = 2
       and then R'First (1) = 1
       and then R'First (2) = 1;
   function Rayleigh_Total_Pressure_Ratio
     (Gamma, Mach : F.Measured) return F.Measured_Result;
   function Rayleigh_Total_Pressure_Ratio
     (Gamma, Mach : F.Measured; R : F.Correlation)
      return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 2
       and then R'Length (2) = 2
       and then R'First (1) = 1
       and then R'First (2) = 1;
end Ricemath_Rayleigh;
