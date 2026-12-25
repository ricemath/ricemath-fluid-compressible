--  Copyright (c) 2026 Kevin J. Rice
with Ricemath_Fluid_Compressible; use Ricemath_Fluid_Compressible;

generic
   type Real is digits <>;
   with package F is new Ricemath_Fluid_Compressible.Numerics (Real);
package Ricemath_Oblique with SPARK_Mode => Off is
   --  IEEE arithmetic and elementary functions are outside SPARK proof.
   --  Angles are radians. Gamma and Mach have no units.
   --  Invalid_Input: finite gamma > 1, then finite mach >= 1.
   --  For beta inputs, check finite 0 < beta <= pi/2 last.
   --  No_Value: beta below the Mach angle, or a nonfinite result.
   --  theta = atan2(2*cos(beta)*(M^2*sin(beta)^2-1),
   --  sin(beta)*(M^2*(gamma+cos(2*beta))+2)).
   function Oblique_Shock_Deflection
     (Gamma, Mach, Beta : Real) return F.Result;
   --  M2 = sqrt((2*r+gamma-1)/(2*gamma-(gamma-1)*r))/sin(beta-theta),
   --  r = 1/(M*sin(beta))^2. The result has no units.
   function Oblique_Shock_Downstream_Mach
     (Gamma, Mach, Beta : Real) return F.Result;
   --  theta at d(theta)/d(beta) = 0, from rationalized cos^2(beta).
   function Oblique_Shock_Max_Deflection (Gamma, Mach : Real) return F.Result;
   --  beta at d(theta)/d(beta) = 0, from rationalized cos^2(beta).
   function Oblique_Shock_Max_Deflection_Wave_Angle
     (Gamma, Mach : Real) return F.Result;
   --  beta at M2 = 1, from the sonic quadratic in cos^2(beta).
   function Oblique_Shock_Sonic_Wave_Angle
     (Gamma, Mach : Real) return F.Result;
   --  theta at M2 = 1, from the same sonic quadratic.
   function Oblique_Shock_Sonic_Deflection
     (Gamma, Mach : Real) return F.Result;
   --  Shared theta-beta-M formula in radians; no checks or errors.
   function Deflection_Of (Gamma, Mach, Beta : Real) return Real;
   --  Measured overloads of the functions above: one measured number per
   --  input, in plain-call order; the nominal value is the plain result.
   function Oblique_Shock_Deflection
     (Gamma, Mach, Beta : F.Measured) return F.Measured_Result;
   function Oblique_Shock_Deflection
     (Gamma, Mach, Beta : F.Measured; R : F.Correlation)
      return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 3
       and then R'Length (2) = 3
       and then R'First (1) = 1
       and then R'First (2) = 1;
   function Oblique_Shock_Downstream_Mach
     (Gamma, Mach, Beta : F.Measured) return F.Measured_Result;
   function Oblique_Shock_Downstream_Mach
     (Gamma, Mach, Beta : F.Measured; R : F.Correlation)
      return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 3
       and then R'Length (2) = 3
       and then R'First (1) = 1
       and then R'First (2) = 1;
   function Oblique_Shock_Max_Deflection
     (Gamma, Mach : F.Measured) return F.Measured_Result;
   function Oblique_Shock_Max_Deflection
     (Gamma, Mach : F.Measured; R : F.Correlation)
      return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 2
       and then R'Length (2) = 2
       and then R'First (1) = 1
       and then R'First (2) = 1;
   function Oblique_Shock_Max_Deflection_Wave_Angle
     (Gamma, Mach : F.Measured) return F.Measured_Result;
   function Oblique_Shock_Max_Deflection_Wave_Angle
     (Gamma, Mach : F.Measured; R : F.Correlation)
      return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 2
       and then R'Length (2) = 2
       and then R'First (1) = 1
       and then R'First (2) = 1;
   function Oblique_Shock_Sonic_Deflection
     (Gamma, Mach : F.Measured) return F.Measured_Result;
   function Oblique_Shock_Sonic_Deflection
     (Gamma, Mach : F.Measured; R : F.Correlation)
      return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 2
       and then R'Length (2) = 2
       and then R'First (1) = 1
       and then R'First (2) = 1;
   function Oblique_Shock_Sonic_Wave_Angle
     (Gamma, Mach : F.Measured) return F.Measured_Result;
   function Oblique_Shock_Sonic_Wave_Angle
     (Gamma, Mach : F.Measured; R : F.Correlation)
      return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 2
       and then R'Length (2) = 2
       and then R'First (1) = 1
       and then R'First (2) = 1;
end Ricemath_Oblique;
