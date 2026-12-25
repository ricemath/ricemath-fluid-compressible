--  Copyright (c) 2026 Kevin J. Rice
with Ricemath_Fluid_Compressible; use Ricemath_Fluid_Compressible;

generic
   type Real is digits <>;
   with package F is new Ricemath_Fluid_Compressible.Numerics (Real);
package Ricemath_Prandtl_Meyer with SPARK_Mode => Off is
   --  IEEE arithmetic and elementary functions are outside SPARK proof.
   --  Angles are radians; gamma and Mach have no units.
   --  Invalid_Input: finite gamma > 1 first, then finite mach >= 1.
   --  No_Value: nonfinite result. k=(gamma+1)/(gamma-1), x=sqrt(M^2-1).
   --  nu=sqrt(k)*atan(x/sqrt(k))-atan(x); series near Mach one.
   function Prandtl_Meyer_Angle (Gamma, Mach : Real) return F.Result;
   --  nu_max=pi/2*(sqrt(k)-1). Invalid_Input: gamma; No_Value: overflow.
   function Prandtl_Meyer_Max_Angle (Gamma : Real) return F.Result;
   --  Solve nu(M)=nu. Invalid_Input: gamma then finite nu >= 0.
   --  No_Value: nu >= nu_max or nonfinite root; No_Convergence: step limit.
   function Prandtl_Meyer_Mach (Gamma, Nu : Real) return F.Result;
   --  Solve nu(M_after)=nu(M)+turn. Invalid_Input: gamma, mach, then turn.
   --  Turn must be finite >= 0; inverse errors pass through unchanged.
   function Expansion_Fan_Mach (Gamma, Mach, Turn : Real) return F.Result;
   --  mu=asin(1/M), atan2 near one. Invalid_Input: finite mach >= 1.
   --  No_Value: nonfinite result. No gamma argument.
   function Mach_Angle (Mach : Real) return F.Result;
   --  Measured overloads: one measured number per input, in plain-call
   --  order. Without R the inputs are independent. The nominal value is the
   --  plain result. Std_dev errors name std_dev. Gradients come from
   --  extrapolated central differences of the plain call.
   function Expansion_Fan_Mach
     (Gamma, Mach, Turn : F.Measured) return F.Measured_Result;
   function Expansion_Fan_Mach
     (Gamma, Mach, Turn : F.Measured; R : F.Correlation)
      return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 3
       and then R'Length (2) = 3
       and then R'First (1) = 1
       and then R'First (2) = 1;
   function Mach_Angle (Mach : F.Measured) return F.Measured_Result;
   function Mach_Angle
     (Mach : F.Measured; R : F.Correlation) return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 1
       and then R'Length (2) = 1
       and then R'First (1) = 1
       and then R'First (2) = 1;
   --  Measured overloads of the functions above: one measured number per
   --  input, in plain-call order; the nominal value is the plain result.
   function Prandtl_Meyer_Angle
     (Gamma, Mach : F.Measured) return F.Measured_Result;
   function Prandtl_Meyer_Angle
     (Gamma, Mach : F.Measured; R : F.Correlation)
      return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 2
       and then R'Length (2) = 2
       and then R'First (1) = 1
       and then R'First (2) = 1;
   function Prandtl_Meyer_Max_Angle
     (Gamma : F.Measured) return F.Measured_Result;
   function Prandtl_Meyer_Max_Angle
     (Gamma : F.Measured; R : F.Correlation)
      return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 1
       and then R'Length (2) = 1
       and then R'First (1) = 1
       and then R'First (2) = 1;
   function Prandtl_Meyer_Mach
     (Gamma, Nu : F.Measured) return F.Measured_Result;
   function Prandtl_Meyer_Mach
     (Gamma, Nu : F.Measured; R : F.Correlation)
      return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 2
       and then R'Length (2) = 2
       and then R'First (1) = 1
       and then R'First (2) = 1;
end Ricemath_Prandtl_Meyer;
