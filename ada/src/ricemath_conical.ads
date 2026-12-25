--  Copyright (c) 2026 Kevin J. Rice
with Ricemath_Fluid_Compressible; use Ricemath_Fluid_Compressible;

generic
   type Real is digits <>;
   with package F is new Ricemath_Fluid_Compressible.Numerics (Real);
package Ricemath_Conical with SPARK_Mode => Off is
   --  Taylor-Maccoll cone at zero incidence. Angles are radians.
   --  Fixed-step Runge-Kutta from the shock until the tangential speed is 0.
   --  Invalid_Input: finite gamma > 1, then finite mach >= 1.
   --  A wave angle must be finite, greater than 0 and at most pi/2.
   --  Theta is the cone half-angle and must be finite and greater than 0.
   --  No_Value: no cone surface, or the cone is past the attached maximum.
   type Cone_Flow is record
      Cone_Angle             : Real;
      Surface_Mach           : Real;
      Surface_Pressure_Ratio : Real;
   end record;
   type Cone_Result
     (Ok                         : Boolean;
      Kind                       : Error_Kind;
      Name_Length, Reason_Length : Text_Length)
   is record
      case Ok is
         when True =>
            Value : Cone_Flow;

         when False =>
            Failure : Error (Kind, Name_Length, Reason_Length);
      end case;
   end record;
   function Conical_Shock_Flow_Taylor_Maccoll
     (Gamma, Mach, Beta : Real) return Cone_Result;
   function Conical_Shock_Max_Cone_Angle_Taylor_Maccoll
     (Gamma, Mach : Real) return F.Result;
   function Conical_Shock_Wave_Angle_Taylor_Maccoll
     (Gamma, Mach, Theta : Real; Branch : Shock_Branch) return F.Result;
   --  Measured overloads: one measured number per input, in plain-call
   --  order. Without R the inputs are independent. The nominal value is the
   --  plain result. Gradients come from extrapolated central differences.
   function Conical_Shock_Flow_Taylor_Maccoll
     (Gamma, Mach, Beta : F.Measured) return F.Measured_Set_Result;
   function Conical_Shock_Flow_Taylor_Maccoll
     (Gamma, Mach, Beta : F.Measured; R : F.Correlation)
      return F.Measured_Set_Result
   with
     Pre =>
       R'Length (1) = 3
       and then R'Length (2) = 3
       and then R'First (1) = 1
       and then R'First (2) = 1;
   function Conical_Shock_Max_Cone_Angle_Taylor_Maccoll
     (Gamma, Mach : F.Measured) return F.Measured_Result;
   function Conical_Shock_Max_Cone_Angle_Taylor_Maccoll
     (Gamma, Mach : F.Measured; R : F.Correlation) return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 2
       and then R'Length (2) = 2
       and then R'First (1) = 1
       and then R'First (2) = 1;
   function Conical_Shock_Wave_Angle_Taylor_Maccoll
     (Gamma, Mach, Theta : F.Measured; Branch : Shock_Branch)
      return F.Measured_Result;
   function Conical_Shock_Wave_Angle_Taylor_Maccoll
     (Gamma, Mach, Theta : F.Measured;
      Branch             : Shock_Branch;
      R                  : F.Correlation) return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 3
       and then R'Length (2) = 3
       and then R'First (1) = 1
       and then R'First (2) = 1;

end Ricemath_Conical;
