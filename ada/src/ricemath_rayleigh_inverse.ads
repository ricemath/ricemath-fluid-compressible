--  Copyright (c) 2026 Kevin J. Rice
with Ricemath_Fluid_Compressible; use Ricemath_Fluid_Compressible;

generic
   type Real is digits <>;
   with package F is new Ricemath_Fluid_Compressible.Numerics (Real);
package Ricemath_Rayleigh_Inverse with SPARK_Mode => Off is
   --  Floating-point arithmetic and elementary functions need IEEE behavior.
   --  All quantities have no units. Mach is found from a Rayleigh ratio.
   --  Invalid_Input: gamma finite > 1, then ratio finite >= 0.
   --  No_Value: no Mach number of the branch gives the ratio.
   --  Solve T0/T0* = ratio. One gives one; zero gives zero (subsonic).
   --  No_Value: ratio > 1, or supersonic ratio <= (g-1)/g*(g+1)/g.
   function Rayleigh_Mach_From_Total_Temperature_Ratio
     (Gamma, Ratio : Real; Branch : Regime) return F.Result;
   --  Solve p0/p0* = ratio. One gives one. No_Value: ratio < 1, or subsonic
   --  ratio above the exact limit at Mach zero (double-double check).
   function Rayleigh_Mach_From_Total_Pressure_Ratio
     (Gamma, Ratio : Real; Branch : Regime) return F.Result;
   --  M = sqrt(((g + 1) / ratio - 1) / g), p/p*.
   --  No_Value: ratio = 0 or ratio above g + 1 (exact sum compared).
   function Rayleigh_Mach_From_Pressure_Ratio
     (Gamma, Ratio : Real) return F.Result;
   --  Double-double helpers: value = Hi + Lo. Public for the tests.
   type DD is record
      Hi, Lo : Real;
   end record;
   function Two_Sum (A, B : Real) return DD;
   function Two_Prod (A, B : Real) return DD;
   function DD_Div (X, Y : DD) return DD;
   function DD_Mul (X, Y : DD) return DD;
   function DD_Ln1p (X : DD) return DD;
   function DD_Artanh_Series (Z : DD) return DD;
   function DD_Exp (X : DD) return DD;
   --  True if ratio is above the exact value of p0/p0* at Mach zero.
   function Ratio_Above_Mach0_Total_Pressure
     (Gamma, Ratio : Real) return Boolean;
   --  Measured overloads of the functions above: one measured number per
   --  input, in plain-call order; the nominal value is the plain result.
   function Rayleigh_Mach_From_Total_Temperature_Ratio
     (Gamma, Ratio : F.Measured; Branch : Regime) return F.Measured_Result;
   function Rayleigh_Mach_From_Total_Temperature_Ratio
     (Gamma, Ratio : F.Measured; Branch : Regime; R : F.Correlation)
      return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 2
       and then R'Length (2) = 2
       and then R'First (1) = 1
       and then R'First (2) = 1;
   function Rayleigh_Mach_From_Total_Pressure_Ratio
     (Gamma, Ratio : F.Measured; Branch : Regime) return F.Measured_Result;
   function Rayleigh_Mach_From_Total_Pressure_Ratio
     (Gamma, Ratio : F.Measured; Branch : Regime; R : F.Correlation)
      return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 2
       and then R'Length (2) = 2
       and then R'First (1) = 1
       and then R'First (2) = 1;
   function Rayleigh_Mach_From_Pressure_Ratio
     (Gamma, Ratio : F.Measured) return F.Measured_Result;
   function Rayleigh_Mach_From_Pressure_Ratio
     (Gamma, Ratio : F.Measured; R : F.Correlation)
      return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 2
       and then R'Length (2) = 2
       and then R'First (1) = 1
       and then R'First (2) = 1;
end Ricemath_Rayleigh_Inverse;
