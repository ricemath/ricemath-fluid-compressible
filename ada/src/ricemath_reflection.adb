--  Copyright (c) 2026 Kevin J. Rice
with Ricemath_Fanno;
with Ricemath_Normal_Shock;
with Ricemath_Oblique;
with Ricemath_Oblique_Wave;

package body Ricemath_Reflection is
   package Shared is new Ricemath_Fanno (Real, F);
   package Shock is new Ricemath_Normal_Shock (Real, F);
   package Oblique is new Ricemath_Oblique (Real, F);
   package Wave is new Ricemath_Oblique_Wave (Real, F);
   function Missing (Reason : String) return Reflection_Result
   is (False,
       No_Value,
       0,
       Reason'Length,
       (No_Value, 0, Reason'Length, Reason));
   function Failed (Item : F.Result) return Reflection_Result is
   begin
      if not Item.Ok then
         return
           (False,
            Item.Kind,
            Item.Name_Length,
            Item.Reason_Length,
            Item.Failure);
      end if;
      return Missing ("the result is not a finite value of the type");
   end Failed;
   function Oblique_Shock_Regular_Reflection
     (Gamma, Mach, Incident_Beta : Real; Branch : Shock_Branch)
      return Reflection_Result
   is
      Deflection : constant F.Result :=
        Oblique.Oblique_Shock_Deflection (Gamma, Mach, Incident_Beta);
      Mach2, Beta2, First, Second : F.Result;
      Turn, Pressure              : Real;
      Subsonic                    : constant String :=
        "the flow behind the incident shock is subsonic";
   begin
      if not Deflection.Ok then
         return Failed (Deflection);
      end if;
      Mach2 :=
        Oblique.Oblique_Shock_Downstream_Mach
          (Gamma, Mach, Incident_Beta);
      if not Mach2.Ok then
         return Failed (Mach2);
      elsif Mach2.Value < 1.0 then
         return Missing (Subsonic);
      end if;
      Turn := F.Maximum (Deflection.Value, 0.0);
      Beta2 :=
        Wave.Oblique_Shock_Wave_Angle (Gamma, Mach2.Value, Turn, Branch);
      if not Beta2.Ok then
         return Failed (Beta2);
      end if;
      First :=
        Shock.Normal_Shock_Pressure_Ratio
          (Gamma, F.Maximum (Mach * F.Sin (Incident_Beta), 1.0));
      Second :=
        Shock.Normal_Shock_Pressure_Ratio
          (Gamma, F.Maximum (Mach2.Value * F.Sin (Beta2.Value), 1.0));
      if not First.Ok then
         return Failed (First);
      elsif not Second.Ok then
         return Failed (Second);
      end if;
      Pressure := First.Value * Second.Value;
      declare
         Downstream : constant F.Result :=
           Oblique.Oblique_Shock_Downstream_Mach
             (Gamma, Mach2.Value, Beta2.Value);
      begin
         if not Downstream.Ok then
            return Failed (Downstream);
         elsif not F.Is_Finite (Pressure) then
            return Missing ("the result is not a finite value of the type");
         end if;
         return
           (True,
            No_Value,
            0,
            0,
            (Deflection.Value,
             Mach2.Value,
             Beta2.Value,
             Beta2.Value - Deflection.Value,
             Downstream.Value,
             Pressure));
      end;
   end Oblique_Shock_Regular_Reflection;
   function End_Wall_Reflected_Shock_Pressure_Ratio
     (Gamma, Incident_Mach : Real) return F.Result
   is
      Checked : constant F.Result :=
        (if not F.Is_Finite (Gamma) or else Gamma <= 1.0
         then Shared.Invalid ("gamma", "must be finite and greater than 1")
         elsif not F.Is_Finite (Incident_Mach) or else Incident_Mach < 1.0
         then Shared.Invalid ("mach", "must be finite and at least 1")
         else Shared.Value (0.0));
      Ratio : F.Result;
      Gm1, R : Real;
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      Ratio := Shock.Normal_Shock_Pressure_Ratio (Gamma, Incident_Mach);
      if not Ratio.Ok then
         return Ratio;
      end if;
      Gm1 := Gamma - 1.0;
      R := Ratio.Value;
      return
        Shared.Value
          (((F.From_F64 (3.0) * Gamma - 1.0) * R - Gm1)
           / (Gm1 * R + Gamma + 1.0));
   end End_Wall_Reflected_Shock_Pressure_Ratio;
end Ricemath_Reflection;
