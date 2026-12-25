--  Copyright (c) 2026 Kevin J. Rice
with Ricemath_Fluid_Compressible; use Ricemath_Fluid_Compressible;

generic
   type Real is digits <>;
   with package F is new Ricemath_Fluid_Compressible.Numerics (Real);
package Ricemath_Reflection with SPARK_Mode => Off is
   --  Regular reflection and an end-wall shock. Angles are radians.
   --  Invalid_Input: finite gamma > 1, then finite mach >= 1.
   --  No_Value: no regular reflection, or a result is not finite.
   type Regular_Reflection is record
      Deflection           : Real;
      Intermediate_Mach    : Real;
      Reflected_Wave_Angle : Real;
      Wall_Angle           : Real;
      Downstream_Mach      : Real;
      Pressure_Ratio       : Real;
   end record;
   type Reflection_Result
     (Ok                         : Boolean;
      Kind                       : Error_Kind;
      Name_Length, Reason_Length : Text_Length)
   is record
      case Ok is
         when True =>
            Value : Regular_Reflection;

         when False =>
            Failure : Error (Kind, Name_Length, Reason_Length);
      end case;
   end record;
   --  Two-shock reflection. Branch selects the reflected shock.
   --  Pressure_Ratio is p3/p1. Incident_Beta is the incident wave angle.
   function Oblique_Shock_Regular_Reflection
     (Gamma, Mach, Incident_Beta : Real; Branch : Shock_Branch)
      return Reflection_Result;
   --  p5/p2 of a normal shock that reflects from a closed end.
   function End_Wall_Reflected_Shock_Pressure_Ratio
     (Gamma, Incident_Mach : Real) return F.Result;
   --  Measured overloads: one measured number per input, in plain-call
   --  order. Without R the inputs are independent. The nominal value is the
   --  plain result. Gradients come from extrapolated central differences.
   function Oblique_Shock_Regular_Reflection
     (Gamma, Mach, Incident_Beta : F.Measured; Branch : Shock_Branch)
      return F.Measured_Set_Result;
   function Oblique_Shock_Regular_Reflection
     (Gamma, Mach, Incident_Beta : F.Measured;
      Branch                     : Shock_Branch;
      R                          : F.Correlation) return F.Measured_Set_Result
   with
     Pre =>
       R'Length (1) = 3
       and then R'Length (2) = 3
       and then R'First (1) = 1
       and then R'First (2) = 1;
   function End_Wall_Reflected_Shock_Pressure_Ratio
     (Gamma, Incident_Mach : F.Measured) return F.Measured_Result;
   function End_Wall_Reflected_Shock_Pressure_Ratio
     (Gamma, Incident_Mach : F.Measured; R : F.Correlation)
      return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 2
       and then R'Length (2) = 2
       and then R'First (1) = 1
       and then R'First (2) = 1;

end Ricemath_Reflection;
