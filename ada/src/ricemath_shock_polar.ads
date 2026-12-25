--  Copyright (c) 2026 Kevin J. Rice
with Ricemath_Fluid_Compressible; use Ricemath_Fluid_Compressible;

generic
   type Real is digits <>;
   with package F is new Ricemath_Fluid_Compressible.Numerics (Real);
package Ricemath_Shock_Polar with SPARK_Mode => Off is
   --  One shock-polar point. Angles are radians. IEEE math is outside SPARK.
   --  Invalid_Input: finite gamma > 1, finite mach >= 1, then wave angle.
   --  No_Value: beta is below the Mach angle, or a result is not finite.
   type Pair is record
      First, Second : Real;
   end record;
   type Pair_Result
     (Ok                         : Boolean;
      Kind                       : Error_Kind;
      Name_Length, Reason_Length : Text_Length)
   is record
      case Ok is
         when True =>
            Value : Pair;

         when False =>
            Failure : Error (Kind, Name_Length, Reason_Length);
      end case;
   end record;
   --  (u/V1, v/V1). u is along the free stream.
   function Shock_Polar_Velocity (Gamma, Mach, Beta : Real) return Pair_Result;
   --  (deflection, p2/p1).
   function Shock_Polar_Pressure (Gamma, Mach, Beta : Real) return Pair_Result;
   --  Measured overloads: one measured number per input, in plain-call
   --  order. Without R the inputs are independent. The nominal value is the
   --  plain result. Gradients come from extrapolated central differences.
   function Shock_Polar_Velocity
     (Gamma, Mach, Beta : F.Measured) return F.Measured_Set_Result;
   function Shock_Polar_Velocity
     (Gamma, Mach, Beta : F.Measured; R : F.Correlation)
      return F.Measured_Set_Result
   with
     Pre =>
       R'Length (1) = 3
       and then R'Length (2) = 3
       and then R'First (1) = 1
       and then R'First (2) = 1;
   function Shock_Polar_Pressure
     (Gamma, Mach, Beta : F.Measured) return F.Measured_Set_Result;
   function Shock_Polar_Pressure
     (Gamma, Mach, Beta : F.Measured; R : F.Correlation)
      return F.Measured_Set_Result
   with
     Pre =>
       R'Length (1) = 3
       and then R'Length (2) = 3
       and then R'First (1) = 1
       and then R'First (2) = 1;

end Ricemath_Shock_Polar;
