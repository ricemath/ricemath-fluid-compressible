--  Copyright (c) 2026 Kevin J. Rice
with Ricemath_Fanno;
with Ricemath_Normal_Shock;
with Ricemath_Oblique;
with Ricemath_Oblique_Wave;

with Ricemath_Uncertainty;

package body Ricemath_Reflection is
   package U is new Ricemath_Uncertainty (Real, F);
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
   function Failed (Item : F.Result) return Reflection_Result;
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
      Subsonic   : constant String :=
        "the flow behind the incident shock is subsonic";
   begin
      if not Deflection.Ok then
         return Failed (Deflection);
      end if;
      declare
         Mach2 : constant F.Result :=
           Oblique.Oblique_Shock_Downstream_Mach (Gamma, Mach, Incident_Beta);
      begin
         if not Mach2.Ok then
            return Failed (Mach2);
         elsif Mach2.Value < 1.0 then
            return Missing (Subsonic);
         end if;
         declare
            Turn  : constant Real := F.Maximum (Deflection.Value, 0.0);
            Beta2 : constant F.Result :=
              Wave.Oblique_Shock_Wave_Angle (Gamma, Mach2.Value, Turn, Branch);
         begin
            if not Beta2.Ok then
               return Failed (Beta2);
            end if;
            declare
               First      : constant F.Result :=
                 Shock.Normal_Shock_Pressure_Ratio
                   (Gamma, F.Maximum (Mach * F.Sin (Incident_Beta), 1.0));
               Second     : constant F.Result :=
                 Shock.Normal_Shock_Pressure_Ratio
                   (Gamma, F.Maximum (Mach2.Value * F.Sin (Beta2.Value), 1.0));
               Downstream : constant F.Result :=
                 Oblique.Oblique_Shock_Downstream_Mach
                   (Gamma, Mach2.Value, Beta2.Value);
            begin
               if not First.Ok then
                  return Failed (First);
               elsif not Second.Ok then
                  return Failed (Second);
               elsif not Downstream.Ok then
                  return Failed (Downstream);
               end if;
               declare
                  Pressure : constant Real := First.Value * Second.Value;
               begin
                  if not F.Is_Finite (Pressure) then
                     return
                       Missing
                         ("the result is not a finite value of the type");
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
            end;
         end;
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
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      declare
         Ratio : constant F.Result :=
           Shock.Normal_Shock_Pressure_Ratio (Gamma, Incident_Mach);
      begin
         if not Ratio.Ok then
            return Ratio;
         end if;
         declare
            Gm1 : constant Real := Gamma - 1.0;
            R   : constant Real := Ratio.Value;
         begin
            return
              Shared.Value
                (((F.From_F64 (3.0) * Gamma - 1.0) * R - Gm1)
                 / (Gm1 * R + Gamma + 1.0));
         end;
      end;
   end End_Wall_Reflected_Shock_Pressure_Ratio;
   No_R : constant F.Correlation (1 .. 0, 1 .. 0) :=
     [others => [others => F.Zero]];

   function Oblique_Shock_Regular_Reflection
     (Gamma, Mach, Incident_Beta : F.Measured; Branch : Shock_Branch)
      return F.Measured_Set_Result
   is
      function Plain_Call (V : F.Gradient; K : Positive) return F.Result;
      function Plain_Call (V : F.Gradient; K : Positive) return F.Result is
         P : constant Reflection_Result :=
           Oblique_Shock_Regular_Reflection (V (1), V (2), V (3), Branch);
      begin
         if not P.Ok then
            return (False, P.Kind, P.Name_Length, P.Reason_Length, P.Failure);
         end if;
         return
           (True,
            No_Value,
            0,
            0,
            (case K is
               when 1      => P.Value.Deflection,
               when 2      => P.Value.Intermediate_Mach,
               when 3      => P.Value.Reflected_Wave_Angle,
               when 4      => P.Value.Wall_Angle,
               when 5      => P.Value.Downstream_Mach,
               when others => P.Value.Pressure_Ratio));
      end Plain_Call;
      function Run is new U.Numeric_Set (6, Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value, Incident_Beta.Value],
           [Gamma.Std_Dev, Mach.Std_Dev, Incident_Beta.Std_Dev],
           [1.0, 1.0, 0.0],
           "gamma,mach,incident_beta",
           No_R);
   end Oblique_Shock_Regular_Reflection;

   function Oblique_Shock_Regular_Reflection
     (Gamma, Mach, Incident_Beta : F.Measured;
      Branch                     : Shock_Branch;
      R                          : F.Correlation) return F.Measured_Set_Result
   is
      function Plain_Call (V : F.Gradient; K : Positive) return F.Result;
      function Plain_Call (V : F.Gradient; K : Positive) return F.Result is
         P : constant Reflection_Result :=
           Oblique_Shock_Regular_Reflection (V (1), V (2), V (3), Branch);
      begin
         if not P.Ok then
            return (False, P.Kind, P.Name_Length, P.Reason_Length, P.Failure);
         end if;
         return
           (True,
            No_Value,
            0,
            0,
            (case K is
               when 1      => P.Value.Deflection,
               when 2      => P.Value.Intermediate_Mach,
               when 3      => P.Value.Reflected_Wave_Angle,
               when 4      => P.Value.Wall_Angle,
               when 5      => P.Value.Downstream_Mach,
               when others => P.Value.Pressure_Ratio));
      end Plain_Call;
      function Run is new U.Numeric_Set (6, Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value, Incident_Beta.Value],
           [Gamma.Std_Dev, Mach.Std_Dev, Incident_Beta.Std_Dev],
           [1.0, 1.0, 0.0],
           "gamma,mach,incident_beta",
           R);
   end Oblique_Shock_Regular_Reflection;

   function End_Wall_Reflected_Shock_Pressure_Ratio
     (Gamma, Incident_Mach : F.Measured) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (End_Wall_Reflected_Shock_Pressure_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Incident_Mach.Value],
           [Gamma.Std_Dev, Incident_Mach.Std_Dev],
           [1.0, 1.0],
           "gamma,incident_mach",
           No_R);
   end End_Wall_Reflected_Shock_Pressure_Ratio;

   function End_Wall_Reflected_Shock_Pressure_Ratio
     (Gamma, Incident_Mach : F.Measured; R : F.Correlation)
      return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (End_Wall_Reflected_Shock_Pressure_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Incident_Mach.Value],
           [Gamma.Std_Dev, Incident_Mach.Std_Dev],
           [1.0, 1.0],
           "gamma,incident_mach",
           R);
   end End_Wall_Reflected_Shock_Pressure_Ratio;

end Ricemath_Reflection;
