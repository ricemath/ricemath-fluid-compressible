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
      Deflection            : Real;
      Intermediate_Mach     : Real;
      Reflected_Wave_Angle  : Real;
      Wall_Angle            : Real;
      Downstream_Mach       : Real;
      Pressure_Ratio        : Real;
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
end Ricemath_Reflection;
