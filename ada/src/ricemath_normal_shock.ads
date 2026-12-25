--  Copyright (c) 2026 Kevin J. Rice
with Ricemath_Fluid_Compressible; use Ricemath_Fluid_Compressible;

generic
   type Real is digits <>;
   with package F is new Ricemath_Fluid_Compressible.Numerics (Real);
package Ricemath_Normal_Shock with SPARK_Mode => Off is
   --  IEEE math is outside SPARK proof; no units; g = gamma.
   --  Invalid_Input: finite gamma > 1, then finite mach >= 1.
   --  No_Value: the result is not finite.
   --  M2 = sqrt((2/M^2+g-1)/(2*g-(g-1)/M^2)).
   function Normal_Shock_Mach (Gamma, Mach : Real) return F.Result;
   --  p2/p1 = 1+2*g/(g+1)*(M-1)*(M+1).
   function Normal_Shock_Pressure_Ratio (Gamma, Mach : Real) return F.Result;
   --  rho2/rho1 = (g+1)/(g-1+2/M^2).
   function Normal_Shock_Density_Ratio (Gamma, Mach : Real) return F.Result;
   --  T2/T1 = (p2/p1)/(rho2/rho1).
   function Normal_Shock_Temperature_Ratio
     (Gamma, Mach : Real) return F.Result;
   --  p02/p01 = (rho2/rho1)^(g/(g-1))/(p2/p1)^(1/(g-1)).
   function Normal_Shock_Total_Pressure_Ratio
     (Gamma, Mach : Real) return F.Result;
   --  p02/p1 = (p2/p1)*(1+(g-1)*M2^2/2)^(g/(g-1)).
   function Normal_Shock_Pitot_Ratio (Gamma, Mach : Real) return F.Result;
   --  Measured overloads: one measured number per input, in plain-call
   --  order. Without R the inputs are independent. The nominal value is the
   --  plain result. Std_dev errors name std_dev. Gradients come from
   --  extrapolated central differences of the plain call.
   function Normal_Shock_Density_Ratio
     (Gamma, Mach : F.Measured) return F.Measured_Result;
   function Normal_Shock_Density_Ratio
     (Gamma, Mach : F.Measured; R : F.Correlation) return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 2
       and then R'Length (2) = 2
       and then R'First (1) = 1
       and then R'First (2) = 1;
   function Normal_Shock_Mach
     (Gamma, Mach : F.Measured) return F.Measured_Result;
   function Normal_Shock_Mach
     (Gamma, Mach : F.Measured; R : F.Correlation) return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 2
       and then R'Length (2) = 2
       and then R'First (1) = 1
       and then R'First (2) = 1;
   --  Measured overloads of the functions above: one measured number per
   --  input, in plain-call order; the nominal value is the plain result.
   function Normal_Shock_Pitot_Ratio
     (Gamma, Mach : F.Measured) return F.Measured_Result;
   function Normal_Shock_Pitot_Ratio
     (Gamma, Mach : F.Measured; R : F.Correlation)
      return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 2
       and then R'Length (2) = 2
       and then R'First (1) = 1
       and then R'First (2) = 1;
   function Normal_Shock_Pressure_Ratio
     (Gamma, Mach : F.Measured) return F.Measured_Result;
   function Normal_Shock_Pressure_Ratio
     (Gamma, Mach : F.Measured; R : F.Correlation)
      return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 2
       and then R'Length (2) = 2
       and then R'First (1) = 1
       and then R'First (2) = 1;
   function Normal_Shock_Temperature_Ratio
     (Gamma, Mach : F.Measured) return F.Measured_Result;
   function Normal_Shock_Temperature_Ratio
     (Gamma, Mach : F.Measured; R : F.Correlation)
      return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 2
       and then R'Length (2) = 2
       and then R'First (1) = 1
       and then R'First (2) = 1;
   function Normal_Shock_Total_Pressure_Ratio
     (Gamma, Mach : F.Measured) return F.Measured_Result;
   function Normal_Shock_Total_Pressure_Ratio
     (Gamma, Mach : F.Measured; R : F.Correlation)
      return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 2
       and then R'Length (2) = 2
       and then R'First (1) = 1
       and then R'First (2) = 1;
end Ricemath_Normal_Shock;
