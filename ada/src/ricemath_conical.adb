--  Copyright (c) 2026 Kevin J. Rice
with Ricemath_Fanno;
with Ricemath_Isentropic;
with Ricemath_Normal_Shock;
with Ricemath_Oblique;

with Ricemath_Uncertainty;

package body Ricemath_Conical is
   package U is new Ricemath_Uncertainty (Real, F);
   package Shared is new Ricemath_Fanno (Real, F);
   package Flow is new Ricemath_Isentropic (Real, F);
   package Shock is new Ricemath_Normal_Shock (Real, F);
   package Oblique is new Ricemath_Oblique (Real, F);
   type State is record
      Vr, Vt : Real;
   end record;
   type March_Result
     (Ok                         : Boolean;
      Kind                       : Error_Kind;
      Name_Length, Reason_Length : Text_Length)
   is record
      case Ok is
         when True =>
            Present       : Boolean;
            Cone, Surface : Real;
            Behind        : Real;

         when False =>
            Failure : Error (Kind, Name_Length, Reason_Length);
      end case;
   end record;
   type Peak_Result
     (Ok                         : Boolean;
      Kind                       : Error_Kind;
      Name_Length, Reason_Length : Text_Length)
   is record
      case Ok is
         when True =>
            Beta, Angle : Real;

         when False =>
            Failure : Error (Kind, Name_Length, Reason_Length);
      end case;
   end record;
   function Missing (Reason : String) return Cone_Result
   is (False,
       No_Value,
       0,
       Reason'Length,
       (No_Value, 0, Reason'Length, Reason));
   function Failed (Item : F.Result) return Cone_Result;
   function Failed (Item : F.Result) return Cone_Result is
   begin goto Plant; <<Plant>> null;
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
   function No_Number (Reason : String) return F.Result
   is (False,
       No_Value,
       0,
       Reason'Length,
       (No_Value, 0, Reason'Length, Reason));
   function Slope (A, Theta, Vr, Vt : Real) return State;
   function Slope (A, Theta, Vr, Vt : Real) return State is
      C   : constant Real := A * (1.0 - Vr * Vr - Vt * Vt);
      Cot : constant Real := F.Cos (Theta) / F.Sin (Theta);
   begin
      return (Vt, (Vt * Vt * Vr - C * (2.0 * Vr + Vt * Cot)) / (C - Vt * Vt));
   end Slope;
   function Step (A, Theta, Vr, Vt, H : Real) return State;
   function Step (A, Theta, Vr, Vt, H : Real) return State is
      D     : constant Real := -H;
      Mid   : constant Real := Theta + 0.5 * D;
      K1    : constant State := Slope (A, Theta, Vr, Vt);
      K2    : constant State :=
        Slope (A, Mid, Vr + 0.5 * D * K1.Vr, Vt + 0.5 * D * K1.Vt);
      K3    : constant State :=
        Slope (A, Mid, Vr + 0.5 * D * K2.Vr, Vt + 0.5 * D * K2.Vt);
      K4    : constant State :=
        Slope (A, Theta + D, Vr + D * K3.Vr, Vt + D * K3.Vt);
      Sixth : constant Real := D / 6.0;
   begin
      return
        (Vr + Sixth * (K1.Vr + 2.0 * (K2.Vr + K3.Vr) + K4.Vr),
         Vt + Sixth * (K1.Vt + 2.0 * (K2.Vt + K3.Vt) + K4.Vt));
   end Step;
   function None return March_Result
   is (True, No_Value, 0, 0, False, 0.0, 0.0, 0.0);
   function Hit (Cone, Surface, Behind : Real) return March_Result
   is (True, No_Value, 0, 0, True, Cone, Surface, Behind);
   function March_Failed (Item : F.Result) return March_Result;
   function March_Failed (Item : F.Result) return March_Result is
   begin
      if not Item.Ok then
         return
           (False,
            Item.Kind,
            Item.Name_Length,
            Item.Reason_Length,
            Item.Failure);
      end if;
      return None;
   end March_Failed;
   function Surface_Hit
     (A, Theta, Vr, Vt, H, Behind : Real) return March_Result;
   function Surface_Hit
     (A, Theta, Vr, Vt, H, Behind : Real) return March_Result
   is
      Low, High, Surface, Squared : Real;
   begin
      Low := 0.0;
      High := H;
      for K in 1 .. F.Mantissa_Digits loop
         declare
            Mid : constant Real := 0.5 * (Low + High);
         begin
            if Step (A, Theta, Vr, Vt, Mid).Vt < 0.0 then
               Low := Mid;
            else
               High := Mid;
            end if;
         end;
         pragma Unreferenced (K);
      end loop;
      Surface := Step (A, Theta, Vr, Vt, High).Vr;
      Squared := Surface * Surface;
      return
        Hit (Theta - High, F.Sqrt (Squared / (A * (1.0 - Squared))), Behind);
   end Surface_Hit;
   function March (Gamma, Mach, Beta : Real) return March_Result;
   function March (Gamma, Mach, Beta : Real) return March_Result is
      Deflection                 : constant F.Result :=
        Oblique.Oblique_Shock_Deflection (Gamma, Mach, Beta);
      Behind                     : constant F.Result :=
        Oblique.Oblique_Shock_Downstream_Mach (Gamma, Mach, Beta);
      A, Speed, H, Theta, Vr, Vt : Real;
      Steps                      : Positive;
      Next                       : State;
   begin
      if not Deflection.Ok then
         return March_Failed (Deflection);
      end if;
      if not Behind.Ok then
         return March_Failed (Behind);
      end if;
      A := 0.5 * (Gamma - 1.0);
      Speed := F.Sqrt (1.0 / (1.0 + 1.0 / (A * Behind.Value * Behind.Value)));
      Steps := (if F.Mantissa_Digits > 24 then 4000 else 500);
      H := Beta / Real (Steps);
      Theta := Beta;
      Vr := Speed * F.Cos (Beta - Deflection.Value);
      Vt := -Speed * F.Sin (Beta - Deflection.Value);
      if Vt >= 0.0 then
         return None;
      end if;
      for K in 1 .. Steps - 1 loop
         Next := Step (A, Theta, Vr, Vt, H);
         if Next.Vt >= 0.0 then
            return Surface_Hit (A, Theta, Vr, Vt, H, Behind.Value);
         end if;
         Theta := Theta - H;
         Vr := Next.Vr;
         Vt := Next.Vt;
         pragma Unreferenced (K);
      end loop;
      return None;
   end March;
   function Angle_Or_Zero (Gamma, Mach, Beta : Real) return F.Result;
   function Angle_Or_Zero (Gamma, Mach, Beta : Real) return F.Result is
      Found : constant March_Result := March (Gamma, Mach, Beta);
   begin
      if not Found.Ok then
         if Found.Kind = No_Value then
            return Shared.Value (0.0);
         end if;
         return
           (False,
            Found.Kind,
            Found.Name_Length,
            Found.Reason_Length,
            Found.Failure);
      elsif not Found.Present then
         return Shared.Value (0.0);
      end if;
      return Shared.Value (Found.Cone);
   end Angle_Or_Zero;
   function Mach_Wave (Mach : Real) return Real
   is (F.Asin (1.0 / Mach));
   function Inputs (Gamma, Mach : Real) return F.Result
   is (if not F.Is_Finite (Gamma) or else Gamma <= 1.0
       then Shared.Invalid ("gamma", "must be finite and greater than 1")
       elsif not F.Is_Finite (Mach) or else Mach < 1.0
       then Shared.Invalid ("mach", "must be finite and at least 1")
       else Shared.Value (0.0));
   function Peak_Failed (Item : F.Result) return Peak_Result;
   function Peak_Failed (Item : F.Result) return Peak_Result is
   begin
      if not Item.Ok then
         return
           (False,
            Item.Kind,
            Item.Name_Length,
            Item.Reason_Length,
            Item.Failure);
      end if;
      return (True, No_Value, 0, 0, 0.0, 0.0);
   end Peak_Failed;
   function Peak (Gamma, Mach : Real) return Peak_Result;
   function Peak (Gamma, Mach : Real) return Peak_Result is
      Checked : constant F.Result := Inputs (Gamma, Mach);
      Ratio   : constant Real := F.From_F64 (0.618_033_988_749_894_9);
      Low     : Real := Mach_Wave (Mach);
      High    : Real := F.Frac_Pi_2;
   begin
      if not Checked.Ok then
         return Peak_Failed (Checked);
      end if;
      for K in 1 .. 40 loop
         declare
            Left    : constant Real := High - Ratio * (High - Low);
            Right   : constant Real := Low + Ratio * (High - Low);
            Left_A  : constant F.Result := Angle_Or_Zero (Gamma, Mach, Left);
            Right_A : constant F.Result := Angle_Or_Zero (Gamma, Mach, Right);
         begin
            if not Left_A.Ok then
               return Peak_Failed (Left_A);
            elsif not Right_A.Ok then
               return Peak_Failed (Right_A);
            elsif Left_A.Value < Right_A.Value then
               Low := Left;
            else
               High := Right;
            end if;
         end;
         pragma Unreferenced (K);
      end loop;
      declare
         Beta  : constant Real := 0.5 * (Low + High);
         Angle : constant F.Result := Angle_Or_Zero (Gamma, Mach, Beta);
      begin
         if not Angle.Ok then
            return Peak_Failed (Angle);
         end if;
         return (True, No_Value, 0, 0, Beta, Angle.Value);
      end;
   end Peak;
   function Wave_Angle (Beta : Real) return F.Result
   is (if F.Is_Finite (Beta) and then Beta > 0.0 and then Beta <= F.Frac_Pi_2
       then Shared.Value (0.0)
       else
         Shared.Invalid
           ("beta", "must be finite, greater than 0 and at most pi / 2"));
   function Conical_Shock_Flow_Taylor_Maccoll
     (Gamma, Mach, Beta : Real) return Cone_Result
   is
      Checked : constant F.Result := Inputs (Gamma, Mach);
      Angle   : constant F.Result := Wave_Angle (Beta);
   begin
      if not Checked.Ok then
         return Failed (Checked);
      end if;
      if not Angle.Ok then
         return Failed (Angle);
      end if;
      declare
         Found : constant March_Result := March (Gamma, Mach, Beta);
         Jump  : constant F.Result :=
           Shock.Normal_Shock_Pressure_Ratio
             (Gamma, F.Maximum (Mach * F.Sin (Beta), 1.0));
         Up    : constant F.Result :=
           Flow.Isentropic_Pressure_Ratio (Gamma, Found.Behind);
         Down  : constant F.Result :=
           Flow.Isentropic_Pressure_Ratio (Gamma, Found.Surface);
         Ratio : Real;
      begin
         if not Found.Ok then
            return
              (False,
               Found.Kind,
               Found.Name_Length,
               Found.Reason_Length,
               Found.Failure);
         elsif not Found.Present then
            return Missing ("no cone surface for this wave angle");
         end if;
         if not Jump.Ok then
            return Failed (Jump);
         elsif not Up.Ok then
            return Failed (Up);
         elsif not Down.Ok then
            return Failed (Down);
         end if;
         Ratio := Jump.Value * (Up.Value / Down.Value);
         if not (F.Is_Finite (Found.Cone)
                 and then F.Is_Finite (Found.Surface)
                 and then F.Is_Finite (Ratio))
         then
            return Missing ("the result is not a finite value of the type");
         end if;
         return (True, No_Value, 0, 0, (Found.Cone, Found.Surface, Ratio));
      end;
   end Conical_Shock_Flow_Taylor_Maccoll;
   function Conical_Shock_Max_Cone_Angle_Taylor_Maccoll
     (Gamma, Mach : Real) return F.Result
   is
      Top : constant Peak_Result := Peak (Gamma, Mach);
   begin
      if not Top.Ok then
         return
           (False, Top.Kind, Top.Name_Length, Top.Reason_Length, Top.Failure);
      elsif Top.Angle > 0.0 then
         return Shared.Value (Top.Angle);
      end if;
      return No_Number ("no attached conical shock");
   end Conical_Shock_Max_Cone_Angle_Taylor_Maccoll;
   function Conical_Shock_Wave_Angle_Taylor_Maccoll
     (Gamma, Mach, Theta : Real; Branch : Shock_Branch) return F.Result
   is
      Top   : constant Peak_Result := Peak (Gamma, Mach);
      Below : Real;
      Above : Real;
   begin
      if not Top.Ok then
         return
           (False, Top.Kind, Top.Name_Length, Top.Reason_Length, Top.Failure);
      elsif not F.Is_Finite (Theta) or else Theta <= 0.0 then
         return Shared.Invalid ("theta", "must be finite and greater than 0");
      elsif Theta > Top.Angle then
         return
           No_Number ("cone angle is above the maximum for an attached shock");
      end if;
      Below := (if Branch = Weak then Mach_Wave (Mach) else F.Frac_Pi_2);
      Above := Top.Beta;
      for K in 1 .. F.Mantissa_Digits loop
         declare
            Mid   : constant Real := 0.5 * (Below + Above);
            Probe : constant F.Result := Angle_Or_Zero (Gamma, Mach, Mid);
         begin
            if not Probe.Ok then
               return Probe;
            elsif Probe.Value < Theta then
               Below := Mid;
            else
               Above := Mid;
            end if;
         end;
         pragma Unreferenced (K);
      end loop;
      return Shared.Value (Above);
   end Conical_Shock_Wave_Angle_Taylor_Maccoll;
   No_R : constant F.Correlation (1 .. 0, 1 .. 0) :=
     [others => [others => F.Zero]];

   function Conical_Shock_Flow_Taylor_Maccoll
     (Gamma, Mach, Beta : F.Measured) return F.Measured_Set_Result
   is
      function Plain_Call (V : F.Gradient; K : Positive) return F.Result;
      function Plain_Call (V : F.Gradient; K : Positive) return F.Result is
         P : constant Cone_Result :=
           Conical_Shock_Flow_Taylor_Maccoll (V (1), V (2), V (3));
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
               when 1      => P.Value.Cone_Angle,
               when 2      => P.Value.Surface_Mach,
               when others => P.Value.Surface_Pressure_Ratio));
      end Plain_Call;
      function Run is new U.Numeric_Set (3, Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value, Beta.Value],
           [Gamma.Std_Dev, Mach.Std_Dev, Beta.Std_Dev],
           [1.0, 1.0, 0.0],
           "gamma,mach,beta",
           No_R);
   end Conical_Shock_Flow_Taylor_Maccoll;

   function Conical_Shock_Flow_Taylor_Maccoll
     (Gamma, Mach, Beta : F.Measured; R : F.Correlation)
      return F.Measured_Set_Result
   is
      function Plain_Call (V : F.Gradient; K : Positive) return F.Result;
      function Plain_Call (V : F.Gradient; K : Positive) return F.Result is
         P : constant Cone_Result :=
           Conical_Shock_Flow_Taylor_Maccoll (V (1), V (2), V (3));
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
               when 1      => P.Value.Cone_Angle,
               when 2      => P.Value.Surface_Mach,
               when others => P.Value.Surface_Pressure_Ratio));
      end Plain_Call;
      function Run is new U.Numeric_Set (3, Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value, Beta.Value],
           [Gamma.Std_Dev, Mach.Std_Dev, Beta.Std_Dev],
           [1.0, 1.0, 0.0],
           "gamma,mach,beta",
           R);
   end Conical_Shock_Flow_Taylor_Maccoll;

   function Conical_Shock_Max_Cone_Angle_Taylor_Maccoll
     (Gamma, Mach : F.Measured) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Conical_Shock_Max_Cone_Angle_Taylor_Maccoll (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value],
           [Gamma.Std_Dev, Mach.Std_Dev],
           [1.0, 1.0],
           "gamma,mach",
           No_R);
   end Conical_Shock_Max_Cone_Angle_Taylor_Maccoll;

   function Conical_Shock_Max_Cone_Angle_Taylor_Maccoll
     (Gamma, Mach : F.Measured; R : F.Correlation) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Conical_Shock_Max_Cone_Angle_Taylor_Maccoll (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value],
           [Gamma.Std_Dev, Mach.Std_Dev],
           [1.0, 1.0],
           "gamma,mach",
           R);
   end Conical_Shock_Max_Cone_Angle_Taylor_Maccoll;

   function Conical_Shock_Wave_Angle_Taylor_Maccoll
     (Gamma, Mach, Theta : F.Measured; Branch : Shock_Branch)
      return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Conical_Shock_Wave_Angle_Taylor_Maccoll
            (V (1), V (2), V (3), Branch));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value, Theta.Value],
           [Gamma.Std_Dev, Mach.Std_Dev, Theta.Std_Dev],
           [1.0, 1.0, 0.0],
           "gamma,mach,theta",
           No_R);
   end Conical_Shock_Wave_Angle_Taylor_Maccoll;

   function Conical_Shock_Wave_Angle_Taylor_Maccoll
     (Gamma, Mach, Theta : F.Measured;
      Branch             : Shock_Branch;
      R                  : F.Correlation) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Conical_Shock_Wave_Angle_Taylor_Maccoll
            (V (1), V (2), V (3), Branch));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value, Theta.Value],
           [Gamma.Std_Dev, Mach.Std_Dev, Theta.Std_Dev],
           [1.0, 1.0, 0.0],
           "gamma,mach,theta",
           R);
   end Conical_Shock_Wave_Angle_Taylor_Maccoll;

end Ricemath_Conical;
