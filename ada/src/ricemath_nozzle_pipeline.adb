--  Copyright (c) 2026 Kevin J. Rice
with Ricemath_Fanno;
with Ricemath_Isentropic;
with Ricemath_Isentropic_Inverse;
with Ricemath_Normal_Shock_Inverse;

package body Ricemath_Nozzle_Pipeline is
   package Core is new Ricemath_Fanno (Real, F);
   package Iso is new Ricemath_Isentropic (Real, F);
   package Inv is new Ricemath_Isentropic_Inverse (Real, F);
   package Shk is new Ricemath_Normal_Shock_Inverse (Real, F);

   function C (X : Long_Float) return Real
   is (F.From_F64 (X));
   function Pw (X : Real; Y : Long_Float) return Real
   is (F.Exp (C (Y) * F.Ln (X)));

   function Positive (Name : String; X : Real) return F.Result
   is (if not F.Is_Finite (X) or else X <= F.Zero
       then Core.Invalid (Name, "must be finite and greater than 0")
       else Core.Value (F.Zero));
   function Non_Negative (Name : String; X : Real) return F.Result
   is (if not F.Is_Finite (X) or else X < F.Zero
       then Core.Invalid (Name, "must be finite and at least 0")
       else Core.Value (F.Zero));
   function Gamma_Ok (K : Real) return F.Result
   is (if not F.Is_Finite (K) or else K <= F.One
       then Core.Invalid ("gamma", "must be finite and greater than 1")
       else Core.Value (F.Zero));
   --  Chain: the first failure wins.
   function Then_Positive
     (Prev : F.Result; Name : String; X : Real) return F.Result
   is (if Prev.Ok then Positive (Name, X) else Prev);
   function Then_Gamma (Prev : F.Result; K : Real) return F.Result
   is (if Prev.Ok then Gamma_Ok (K) else Prev);
   function Then_Non_Negative
     (Prev : F.Result; Name : String; X : Real) return F.Result
   is (if Prev.Ok then Non_Negative (Name, X) else Prev);
   function Then_Check
     (Prev : F.Result; Good : Boolean; Name, Reason : String) return F.Result
   is (if Prev.Ok and then not Good
       then Core.Invalid (Name, Reason)
       else Prev);

   function No_Value_Result (Reason : String) return F.Result
   is (False,
       No_Value,
       0,
       Reason'Length,
       (No_Value, 0, Reason'Length, Reason));

   function Flow_Param (K, Mach : Real) return Real;
   function Flow_Param (K, Mach : Real) return Real is
      Q : constant Real := (K - F.One) * F.Half * Mach * Mach;
      E : constant Real := -(K + F.One) / (F.Two * (K - F.One));
   begin
      return F.Sqrt (K) * Mach * F.Exp (E * F.Ln_1p (Q));
   end Flow_Param;

   function Static_Ratio (K, Mach : Real) return F.Result;
   function Static_Ratio (K, Mach : Real) return F.Result is
      P : constant F.Result := Iso.Isentropic_Pressure_Ratio (K, Mach);
   begin
      return (if P.Ok then Core.Value (F.One / P.Value) else P);
   end Static_Ratio;

   function Mass_Flow_Parameter (Mach, K : Real) return F.Result is
      Checked : constant F.Result :=
        Then_Non_Negative (Gamma_Ok (K), "mach", Mach);
   begin
      return
        (if Checked.Ok then Core.Value (Flow_Param (K, Mach)) else Checked);
   end Mass_Flow_Parameter;

   function Choked_Flow_Parameter (K : Real) return F.Result is
      Checked : constant F.Result := Gamma_Ok (K);
   begin
      return
        (if Checked.Ok then Core.Value (Flow_Param (K, F.One)) else Checked);
   end Choked_Flow_Parameter;

   function Mass_Flow (Area, Mach, P0, T0, K, R : Real) return F.Result is
      Checked : constant F.Result :=
        Then_Positive
          (Then_Gamma
             (Then_Positive
                (Then_Positive
                   (Then_Non_Negative (Positive ("area", Area), "mach", Mach),
                    "p0",
                    P0),
                 "t0",
                 T0),
              K),
           "r",
           R);
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      return Core.Value (Area * P0 * Flow_Param (K, Mach) / F.Sqrt (R * T0));
   end Mass_Flow;

   function Choked_Mass_Flow (Throat_Area, P0, T0, K, R : Real) return F.Result
   is (Mass_Flow (Throat_Area, F.One, P0, T0, K, R));

   function Throat_Area_For_Mass_Flow
     (Mdot, P0, T0, K, R : Real) return F.Result
   is
      Checked : constant F.Result :=
        Then_Positive
          (Then_Gamma
             (Then_Positive
                (Then_Positive (Positive ("mdot", Mdot), "p0", P0), "t0", T0),
              K),
           "r",
           R);
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      return
        Core.Value (Mdot * F.Sqrt (R * T0) / (P0 * Flow_Param (K, F.One)));
   end Throat_Area_For_Mass_Flow;

   function Critical_Pressure_Ratio (K : Real) return F.Result is
      Checked : constant F.Result := Gamma_Ok (K);
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      return Core.Value (F.Exp (K / (K - F.One) * F.Ln (F.Two / (K + F.One))));
   end Critical_Pressure_Ratio;

   function Failed_Discharge (Item : F.Result) return Discharge_Result
   is (False, Item.Kind, Item.Name_Length, Item.Reason_Length, Item.Failure);
   function Failed_Ratios (Item : F.Result) return Ratios_Result
   is (False, Item.Kind, Item.Name_Length, Item.Reason_Length, Item.Failure);
   function Failed_Regime (Item : F.Result) return Regime_Result
   is (False, Item.Kind, Item.Name_Length, Item.Reason_Length, Item.Failure);
   function Failed_Shock (Item : F.Result) return Shock_Result
   is (False, Item.Kind, Item.Name_Length, Item.Reason_Length, Item.Failure);

   function Discharge_Mass_Flow
     (Area, P0, T0, Back_Pressure, K, R, Discharge_Coefficient : Real)
      return Discharge_Result
   is
      Checked  : constant F.Result :=
        Then_Positive
          (Then_Gamma
             (Then_Check
                (Then_Positive
                   (Then_Positive
                      (Then_Positive (Positive ("area", Area), "p0", P0),
                       "t0",
                       T0),
                    "back_pressure",
                    Back_Pressure),
                 Back_Pressure <= P0,
                 "back_pressure",
                 "must be at most p0"),
              K),
           "r",
           R);
      Cd_Check : constant F.Result :=
        (if Checked.Ok
         then Positive ("discharge_coefficient", Discharge_Coefficient)
         else Checked);
   begin
      if not Cd_Check.Ok then
         return Failed_Discharge (Cd_Check);
      end if;
      declare
         X      : constant Real := Back_Pressure / P0;
         Crit   : constant F.Result := Critical_Pressure_Ratio (K);
         Choked : constant Boolean := Crit.Ok and then X <= Crit.Value;
         E      : constant Real := -(K - F.One) / K;
         Mach   : constant Real :=
           (if Choked
            then F.One
            else F.Sqrt (F.Two / (K - F.One) * F.Exp_M1 (E * F.Ln (X))));
         Flow   : constant F.Result := Mass_Flow (Area, Mach, P0, T0, K, R);
         Total  : constant F.Result :=
           (if Flow.Ok
            then Core.Value (Flow.Value * Discharge_Coefficient)
            else Flow);
      begin
         if not Total.Ok then
            return Failed_Discharge (Total);
         end if;
         return (True, No_Value, 0, 0, (Total.Value, Choked));
      end;
   end Discharge_Mass_Flow;

   function Area_Ratio_Check (Area_Ratio : Real) return F.Result
   is (if F.Is_Finite (Area_Ratio) and then Area_Ratio >= F.One
       then Core.Value (F.Zero)
       else Core.Invalid ("area_ratio", "must be finite and at least 1"));

   function Nozzle_Pressure_Ratios (Area_Ratio, K : Real) return Ratios_Result
   is
      Checked : constant F.Result :=
        Then_Gamma (Area_Ratio_Check (Area_Ratio), K);
   begin
      if not Checked.Ok then
         return Failed_Ratios (Checked);
      end if;
      declare
         M1 : constant F.Result :=
           Inv.Isentropic_Mach_From_Area_Ratio (K, Area_Ratio, Subsonic);
         M3 : constant F.Result :=
           Inv.Isentropic_Mach_From_Area_Ratio (K, Area_Ratio, Supersonic);
      begin
         if not M1.Ok then
            return Failed_Ratios (M1);
         elsif not M3.Ok then
            return Failed_Ratios (M3);
         end if;
         declare
            S1 : constant F.Result := Static_Ratio (K, M1.Value);
            S3 : constant F.Result := Static_Ratio (K, M3.Value);
         begin
            if not S1.Ok then
               return Failed_Ratios (S1);
            elsif not S3.Ok then
               return Failed_Ratios (S3);
            end if;
            declare
               R2  : constant Real :=
                 S3.Value
                 * (F.One
                    + F.Two * K / (K + F.One) * (M3.Value * M3.Value - F.One));
               Fin : constant F.Result := Core.Value (R2);
            begin
               if not Fin.Ok then
                  return Failed_Ratios (Fin);
               end if;
               return (True, No_Value, 0, 0, (S1.Value, R2, S3.Value));
            end;
         end;
      end;
   end Nozzle_Pressure_Ratios;

   function Back_Ratio_Check (X : Real) return F.Result
   is (if F.Is_Finite (X) and then X > F.Zero and then X <= F.One
       then Core.Value (F.Zero)
       else
         Core.Invalid
           ("back_pressure_ratio",
            "must be finite, greater than 0 and at most 1"));

   function Nozzle_Regime_Of
     (Area_Ratio, Back_Pressure_Ratio, K : Real) return Regime_Result
   is
      Checked : constant F.Result :=
        Then_Gamma
          ((if Area_Ratio_Check (Area_Ratio).Ok
            then Back_Ratio_Check (Back_Pressure_Ratio)
            else Area_Ratio_Check (Area_Ratio)),
           K);
   begin
      if not Checked.Ok then
         return Failed_Regime (Checked);
      end if;
      declare
         P : constant Ratios_Result := Nozzle_Pressure_Ratios (Area_Ratio, K);
         X : constant Real := Back_Pressure_Ratio;
      begin
         if not P.Ok then
            return (False, P.Kind, P.Name_Length, P.Reason_Length, P.Failure);
         end if;
         return
           (True,
            No_Value,
            0,
            0,
            (if X > P.Value.R1
             then Subsonic_Flow
             elsif X > P.Value.R2
             then Shock_Inside
             elsif abs (X - P.Value.R3) <= C (1.0e-9) * P.Value.R3
             then Design
             elsif X > P.Value.R3
             then Overexpanded
             else Underexpanded));
      end;
   end Nozzle_Regime_Of;

   function Nozzle_Shock_Location
     (Area_Ratio, Back_Pressure_Ratio, K : Real) return Shock_Result
   is
      Regime : constant Regime_Result :=
        Nozzle_Regime_Of (Area_Ratio, Back_Pressure_Ratio, K);
   begin
      if not Regime.Ok then
         return
           (False,
            Regime.Kind,
            Regime.Name_Length,
            Regime.Reason_Length,
            Regime.Failure);
      elsif Regime.Value /= Shock_Inside then
         return
           Failed_Shock
             (No_Value_Result ("the nozzle regime is not Shock_Inside"));
      end if;
      declare
         Fstar  : constant Real := Flow_Param (K, F.One);
         Target : constant Real := Fstar / (Area_Ratio * Back_Pressure_Ratio);
         Lo     : Real := F.Zero;
         Hi     : Real := F.One;
         Mid    : Real;
      begin
         --  The ratio flow parameter / static ratio is K^0.5 M (1+q)^0.5,
         --  increasing in M: bisection on (0, 1).
         for Step in 1 .. 400 loop
            Mid := Lo + (Hi - Lo) * F.Half;
            exit when Mid <= Lo or else Mid >= Hi;
            declare
               S : constant F.Result := Static_Ratio (K, Mid);
            begin
               if not S.Ok then
                  return Failed_Shock (S);
               end if;
               if Flow_Param (K, Mid) / S.Value < Target then
                  Lo := Mid;
               else
                  Hi := Mid;
               end if;
            end;
         end loop;
         declare
            Me : constant Real := Lo + (Hi - Lo) * F.Half;
            Pt : constant Real :=
              F.Minimum (Fstar / (Area_Ratio * Flow_Param (K, Me)), F.One);
            Ms : constant F.Result :=
              Shk.Normal_Shock_Mach_From_Total_Pressure_Ratio (K, Pt);
         begin
            if not Ms.Ok then
               return Failed_Shock (Ms);
            end if;
            declare
               As : constant F.Result :=
                 Iso.Isentropic_Area_Ratio (K, Ms.Value);
            begin
               if not As.Ok then
                  return Failed_Shock (As);
               end if;
               return (True, No_Value, 0, 0, (Ms.Value, As.Value, Me, Pt));
            end;
         end;
      end;
   end Nozzle_Shock_Location;

   function Thrust_Coefficient
     (Area_Ratio, Ambient_Pressure_Ratio, K : Real) return F.Result
   is
      Checked : constant F.Result :=
        Then_Gamma
          (Then_Non_Negative
             (Area_Ratio_Check (Area_Ratio),
              "ambient_pressure_ratio",
              Ambient_Pressure_Ratio),
           K);
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      declare
         Me : constant F.Result :=
           Inv.Isentropic_Mach_From_Area_Ratio (K, Area_Ratio, Supersonic);
      begin
         if not Me.Ok then
            return Me;
         end if;
         declare
            Pe : constant F.Result := Static_Ratio (K, Me.Value);
            Q  : constant Real := (K - F.One) * F.Half * Me.Value * Me.Value;
         begin
            if not Pe.Ok then
               return Pe;
            end if;
            return
              Core.Value
                (Flow_Param (K, F.One)
                 * Me.Value
                 * F.Sqrt (K)
                 / F.Sqrt (F.One + Q)
                 + (Pe.Value - Ambient_Pressure_Ratio) * Area_Ratio);
         end;
      end;
   end Thrust_Coefficient;

   function Thrust (Throat_Area, P0, Coefficient : Real) return F.Result is
      Checked : constant F.Result :=
        Then_Check
          (Then_Positive (Positive ("area", Throat_Area), "p0", P0),
           F.Is_Finite (Coefficient),
           "coefficient",
           "must be finite");
   begin
      return
        (if Checked.Ok
         then Core.Value (Coefficient * P0 * Throat_Area)
         else Checked);
   end Thrust;

   function Characteristic_Velocity (T0, K, R : Real) return F.Result is
      Checked : constant F.Result :=
        Then_Positive (Then_Gamma (Positive ("t0", T0), K), "r", R);
   begin
      return
        (if Checked.Ok
         then Core.Value (F.Sqrt (R * T0) / Flow_Param (K, F.One))
         else Checked);
   end Characteristic_Velocity;

   function Specific_Impulse
     (Thrust_Coefficient, Characteristic_Velocity : Real) return F.Result
   is
      Checked : constant F.Result :=
        Then_Positive
          (Then_Check
             (Core.Value (F.Zero),
              F.Is_Finite (Thrust_Coefficient),
              "thrust_coefficient",
              "must be finite"),
           "characteristic_velocity",
           Characteristic_Velocity);
   begin
      return
        (if Checked.Ok
         then
           Core.Value
             (Thrust_Coefficient * Characteristic_Velocity / C (9.80665))
         else Checked);
   end Specific_Impulse;

   --  Pipeline formulas.
   type Kind_Of_D is (Power, Spitzglass_Kind, Oliphant_Kind);
   type Par is record
      C, A, N, Sg, Mu, D : Long_Float;
      Uses_Z             : Boolean;
      Kind               : Kind_Of_D;
   end record;

   function Par_Of (Formula : Pipeline_Formula) return Par
   is (case Formula is
         when Weymouth        =>
           (137.32958, 1.0, 0.5, 0.5, 0.0, 2.667, True, Power),
         when Panhandle_A     =>
           (158.02053,
            1.0788,
            0.5394,
            0.5394 * 0.8539,
            0.0,
            2.6182,
            True,
            Power),
         when Panhandle_B     =>
           (152.88116, 1.02, 0.51, 0.51 * 0.961, 0.0, 2.53, True, Power),
         when Spitzglass_High =>
           (125.1060, 1.0, 0.5, 0.5, 0.0, 2.5, True, Spitzglass_Kind),
         when Oliphant        =>
           (84.5872, 1.0, 0.5, 0.5, 0.0, 2.5, False, Oliphant_Kind),
         when Fritzsche       =>
           (93.5, 1.0, 0.538, 0.538 * 0.8587, 0.0, 2.69, True, Power),
         when Muller          =>
           (15.7743, 1.0, 0.575, 0.425, 0.15, 2.725, True, Power),
         when Igt             =>
           (24.6241,
            1.0,
            5.0 / 9.0,
            4.0 / 9.0,
            1.0 / 9.0,
            8.0 / 3.0,
            True,
            Power));

   function New_Pipeline_Input
     (Sg, T_Avg, Length, Diameter, P1, P2 : Real) return Pipeline_Input
   is (Sg         => Sg,
       T_Avg      => T_Avg,
       Length     => Length,
       Diameter   => Diameter,
       P1         => P1,
       P2         => P2,
       Z_Avg      => F.One,
       Efficiency => F.One,
       Viscosity  => C (1.0e-5),
       T_Std      => C (288.7),
       P_Std      => C (101_325.0));

   function G_Of_D (P : Par; D : Real) return Real;
   function G_Of_D (P : Par; D : Real) return Real is
   begin
      case P.Kind is
         when Spitzglass_Kind =>
            return
              Pw (D, 2.5)
              / F.Sqrt (F.One + C (0.09144) / D + C (150.0 / 127.0) * D);

         when Oliphant_Kind   =>
            return Pw (D, 2.5) + C (0.20915) * Pw (D, 3.0);

         when Power           =>
            return Pw (D, P.D);
      end case;
   end G_Of_D;

   function Core_Flow
     (Formula : Pipeline_Formula;
      I       : Pipeline_Input;
      Dp2     : Real;
      L       : Real;
      D       : Real) return F.Result;
   function Core_Flow
     (Formula : Pipeline_Formula;
      I       : Pipeline_Input;
      Dp2     : Real;
      L       : Real;
      D       : Real) return F.Result
   is
      P   : constant Par := Par_Of (Formula);
      Den : constant Real :=
        (if P.Uses_Z then L * I.T_Avg * I.Z_Avg else L * I.T_Avg);
      Q   : Real :=
        C (P.C)
        * I.Efficiency
        * Pw (I.T_Std / I.P_Std, P.A)
        * Pw (Dp2 / Den, P.N)
        / Pw (I.Sg, P.Sg)
        * G_Of_D (P, D);
   begin
      if P.Mu /= 0.0 then
         Q := Q / Pw (I.Viscosity, P.Mu);
      end if;
      return Core.Value (Q);
   end Core_Flow;

   function Check_Pipe
     (Formula : Pipeline_Formula;
      I       : Pipeline_Input;
      Skip_P1 : Boolean := False;
      Skip_P2 : Boolean := False;
      Skip_L  : Boolean := False;
      Skip_D  : Boolean := False) return F.Result;
   function Check_Pipe
     (Formula : Pipeline_Formula;
      I       : Pipeline_Input;
      Skip_P1 : Boolean := False;
      Skip_P2 : Boolean := False;
      Skip_L  : Boolean := False;
      Skip_D  : Boolean := False) return F.Result
   is
      function Maybe
        (Skip : Boolean; Prev : F.Result; Name : String; X : Real)
         return F.Result
      is (if Skip then Prev else Then_Positive (Prev, Name, X));
      Head    : constant F.Result :=
        Maybe
          (Skip_D,
           Maybe
             (Skip_L,
              Then_Positive (Positive ("sg", I.Sg), "t_avg", I.T_Avg),
              "length",
              I.Length),
           "diameter",
           I.Diameter);
      Mid     : constant F.Result :=
        Then_Positive
          (Then_Positive
             (Maybe (Skip_P2, Maybe (Skip_P1, Head, "p1", I.P1), "p2", I.P2),
              "z_avg",
              I.Z_Avg),
           "efficiency",
           I.Efficiency);
      Visc    : constant F.Result :=
        Maybe (Par_Of (Formula).Mu = 0.0, Mid, "viscosity", I.Viscosity);
      R       : constant F.Result :=
        Then_Positive
          (Then_Positive (Visc, "t_std", I.T_Std), "p_std", I.P_Std);
      --  A formula or a solve may ignore a field, but NaN is never valid.
      Not_Nan : constant F.Result :=
        Then_Check
          (Then_Check
             (Then_Check
                (Then_Check
                   (Then_Check
                      (R, I.Length = I.Length, "length", "must not be NaN"),
                    I.Diameter = I.Diameter,
                    "diameter",
                    "must not be NaN"),
                 I.P1 = I.P1,
                 "p1",
                 "must not be NaN"),
              I.P2 = I.P2,
              "p2",
              "must not be NaN"),
           I.Viscosity = I.Viscosity,
           "viscosity",
           "must not be NaN");
   begin
      if Skip_P1 or else Skip_P2 then
         return Not_Nan;
      end if;
      return Then_Check (Not_Nan, I.P2 < I.P1, "p2", "must be less than p1");
   end Check_Pipe;

   function Dp2_Of (I : Pipeline_Input) return Real
   is ((I.P1 - I.P2) * (I.P1 + I.P2));

   function Pipeline_Flow
     (Formula : Pipeline_Formula; Input : Pipeline_Input) return F.Result
   is
      Checked : constant F.Result := Check_Pipe (Formula, Input);
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      return
        Core_Flow
          (Formula, Input, Dp2_Of (Input), Input.Length, Input.Diameter);
   end Pipeline_Flow;

   function Pipeline_Flow_All (Input : Pipeline_Input) return Flow_All_Result
   is
      Out_Flows : Flow_Array := [others => F.Zero];
      Checked   : constant F.Result := Check_Pipe (Muller, Input);
   begin
      if not Checked.Ok then
         return
           (False,
            Checked.Kind,
            Checked.Name_Length,
            Checked.Reason_Length,
            Checked.Failure);
      end if;
      for Formula in Pipeline_Formula loop
         declare
            Q : constant F.Result := Pipeline_Flow (Formula, Input);
         begin
            if not Q.Ok then
               return
                 (False, Q.Kind, Q.Name_Length, Q.Reason_Length, Q.Failure);
            end if;
            Out_Flows (Formula) := Q.Value;
         end;
      end loop;
      return (True, No_Value, 0, 0, Out_Flows);
   end Pipeline_Flow_All;

   function Dp2_For_Flow
     (Formula : Pipeline_Formula; I : Pipeline_Input; Q : Real)
      return F.Result;
   function Dp2_For_Flow
     (Formula : Pipeline_Formula; I : Pipeline_Input; Q : Real) return F.Result
   is
      Checked : constant F.Result := Positive ("q", Q);
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      declare
         K : constant F.Result :=
           Core_Flow (Formula, I, F.One, I.Length, I.Diameter);
      begin
         if not K.Ok then
            return K;
         end if;
         return Core.Value (Pw (Q / K.Value, 1.0 / Par_Of (Formula).N));
      end;
   end Dp2_For_Flow;

   function Pipeline_Inlet_Pressure
     (Formula : Pipeline_Formula; Input : Pipeline_Input; Q : Real)
      return F.Result
   is
      Checked : constant F.Result :=
        Check_Pipe (Formula, Input, Skip_P1 => True);
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      declare
         Dp2 : constant F.Result := Dp2_For_Flow (Formula, Input, Q);
      begin
         return
           (if Dp2.Ok
            then Core.Value (F.Sqrt (Input.P2 * Input.P2 + Dp2.Value))
            else Dp2);
      end;
   end Pipeline_Inlet_Pressure;

   function Pipeline_Outlet_Pressure
     (Formula : Pipeline_Formula; Input : Pipeline_Input; Q : Real)
      return F.Result
   is
      Checked : constant F.Result :=
        Check_Pipe (Formula, Input, Skip_P2 => True);
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      declare
         Dp2 : constant F.Result := Dp2_For_Flow (Formula, Input, Q);
      begin
         if not Dp2.Ok then
            return Dp2;
         end if;
         declare
            Rest : constant Real := Input.P1 * Input.P1 - Dp2.Value;
         begin
            if Rest <= F.Zero then
               return
                 No_Value_Result
                   ("the flow is above the flow at zero outlet pressure");
            end if;
            return Core.Value (F.Sqrt (Rest));
         end;
      end;
   end Pipeline_Outlet_Pressure;

   function Pipeline_Length
     (Formula : Pipeline_Formula; Input : Pipeline_Input; Q : Real)
      return F.Result
   is
      Checked : constant F.Result :=
        Then_Positive (Check_Pipe (Formula, Input, Skip_L => True), "q", Q);
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      declare
         K : constant F.Result :=
           Core_Flow (Formula, Input, Dp2_Of (Input), F.One, Input.Diameter);
      begin
         return
           (if K.Ok
            then Core.Value (Pw (K.Value / Q, 1.0 / Par_Of (Formula).N))
            else K);
      end;
   end Pipeline_Length;

   function Pipeline_Diameter
     (Formula : Pipeline_Formula; Input : Pipeline_Input; Q : Real)
      return F.Result
   is
      Checked : constant F.Result :=
        Then_Positive (Check_Pipe (Formula, Input, Skip_D => True), "q", Q);
      P       : constant Par := Par_Of (Formula);
      Dp2     : constant Real := Dp2_Of (Input);
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      if P.Kind = Power then
         declare
            K : constant F.Result :=
              Core_Flow (Formula, Input, Dp2, Input.Length, F.One);
         begin
            return
              (if K.Ok then Core.Value (Pw (Q / K.Value, 1.0 / P.D)) else K);
         end;
      end if;
      declare
         Lo  : Real := C (-9.210340371976182);
         Hi  : Real := C (6.907755278982137);
         Mid : Real;
         function H (X : Real) return F.Result;
         function H (X : Real) return F.Result is
            V : constant F.Result :=
              Core_Flow (Formula, Input, Dp2, Input.Length, F.Exp (X));
         begin
            return (if V.Ok then Core.Value (V.Value - Q) else V);
         end H;
         Hl  : constant F.Result := H (Lo);
         Hh  : constant F.Result := H (Hi);
      begin
         if not Hl.Ok then
            return Hl;
         elsif not Hh.Ok then
            return Hh;
         elsif Hl.Value > F.Zero or else Hh.Value < F.Zero then
            return
              No_Value_Result
                ("no diameter between 1e-4 m and 1e3 m gives this flow");
         end if;
         for Step in 1 .. 200 loop
            Mid := Lo + (Hi - Lo) * F.Half;
            exit when Mid <= Lo or else Mid >= Hi;
            declare
               V : constant F.Result := H (Mid);
            begin
               if not V.Ok then
                  return V;
               end if;
               if V.Value < F.Zero then
                  Lo := Mid;
               else
                  Hi := Mid;
               end if;
            end;
         end loop;
         return Core.Value (F.Exp (Lo + (Hi - Lo) * F.Half));
      end;
   end Pipeline_Diameter;

   --  Compressor work.
   function K_Ok (K : Real) return F.Result
   is (if F.Is_Finite (K) and then K > F.One
       then Core.Value (F.Zero)
       else Core.Invalid ("k", "must be finite and greater than 1"));
   function Eta_Ok (Name : String; E : Real) return F.Result
   is (if F.Is_Finite (E) and then E > F.Zero and then E <= F.One
       then Core.Value (F.Zero)
       else
         Core.Invalid (Name, "must be finite, greater than 0 and at most 1"));
   function Ratio_Ok (Pr : Real) return F.Result
   is (if F.Is_Finite (Pr) and then Pr > F.One
       then Core.Value (F.Zero)
       else
         Core.Invalid ("pressure_ratio", "must be finite and greater than 1"));
   function Then_Result (Prev, Next : F.Result) return F.Result
   is (if Prev.Ok then Next else Prev);

   function Isothermal_Work_Compression (P1, P2, T, Z : Real) return F.Result
   is
      Checked : constant F.Result :=
        Then_Positive
          (Then_Positive
             (Then_Positive (Positive ("p1", P1), "p2", P2), "t", T),
           "z",
           Z);
   begin
      return
        (if Checked.Ok
         then Core.Value (Z * C (Gas_Constant) * T * F.Ln (P2 / P1))
         else Checked);
   end Isothermal_Work_Compression;

   function Isentropic_Work_Compression
     (T1, K, P1, P2, Z, Eta : Real) return F.Result
   is
      Checked : constant F.Result :=
        Then_Result
          (Then_Positive
             (Then_Positive
                (Then_Positive
                   (Then_Result (Positive ("t1", T1), K_Ok (K)), "p1", P1),
                 "p2",
                 P2),
              "z",
              Z),
           Eta_Ok ("eta", Eta));
      A       : constant Real := (K - F.One) / K;
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      return
        Core.Value
          (Z
           * C (Gas_Constant)
           * T1
           * F.Exp_M1 (A * F.Ln (P2 / P1))
           / (A * Eta));
   end Isentropic_Work_Compression;

   function Isentropic_T_Rise_Compression
     (T1, P1, P2, K, Eta : Real) return F.Result
   is
      Checked : constant F.Result :=
        Then_Result
          (Then_Result
             (Then_Positive
                (Then_Positive (Positive ("t1", T1), "p1", P1), "p2", P2),
              K_Ok (K)),
           Eta_Ok ("eta", Eta));
      A       : constant Real := (K - F.One) / K;
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      return Core.Value (T1 + T1 * F.Exp_M1 (A * F.Ln (P2 / P1)) / Eta);
   end Isentropic_T_Rise_Compression;

   function Polytropic_Exponent (K, Eta_P : Real) return F.Result is
      Checked : constant F.Result :=
        Then_Result (K_Ok (K), Eta_Ok ("eta_p", Eta_P));
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      declare
         Den : constant Real := F.One - K * (F.One - Eta_P);
      begin
         if Den <= F.Zero then
            return
              No_Value_Result
                ("the exponent is not finite or negative for this efficiency");
         end if;
         return Core.Value (K * Eta_P / Den);
      end;
   end Polytropic_Exponent;

   function Polytropic_Efficiency_From_Exponent (K, N : Real) return F.Result
   is
      Checked : constant F.Result :=
        Then_Check
          (K_Ok (K),
           F.Is_Finite (N) and then N > F.One,
           "n",
           "must be finite and greater than 1");
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      declare
         E : constant Real := N * (K - F.One) / (K * (N - F.One));
      begin
         if not (E > F.Zero and then E <= F.One) then
            return
              No_Value_Result
                ("the efficiency is not in (0, 1] for this exponent");
         end if;
         return Core.Value (E);
      end;
   end Polytropic_Efficiency_From_Exponent;

   function Eta_S_Of (Pr, K, Eta_P : Real) return Real;
   function Eta_S_Of (Pr, K, Eta_P : Real) return Real is
      L : constant Real := F.Ln (Pr);
      A : constant Real := (K - F.One) / K;
   begin
      return F.Exp_M1 (A * L) / F.Exp_M1 (A * L / Eta_P);
   end Eta_S_Of;

   function Isentropic_Efficiency_From_Polytropic
     (Pressure_Ratio, K, Eta_P : Real) return F.Result
   is
      Checked : constant F.Result :=
        Then_Result
          (Then_Result (Ratio_Ok (Pressure_Ratio), K_Ok (K)),
           Eta_Ok ("eta_p", Eta_P));
   begin
      return
        (if Checked.Ok
         then Core.Value (Eta_S_Of (Pressure_Ratio, K, Eta_P))
         else Checked);
   end Isentropic_Efficiency_From_Polytropic;

   function Polytropic_Efficiency_From_Isentropic
     (Pressure_Ratio, K, Eta_S : Real) return F.Result
   is
      Checked : constant F.Result :=
        Then_Result
          (Then_Result (Ratio_Ok (Pressure_Ratio), K_Ok (K)),
           Eta_Ok ("eta_s", Eta_S));
      Lo      : Real := F.Zero;
      Hi      : Real := F.One;
      Mid     : Real;
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      for Step in 1 .. 200 loop
         Mid := Lo + (Hi - Lo) * F.Half;
         exit when Mid <= Lo or else Mid >= Hi;
         declare
            S : constant Real := Eta_S_Of (Pressure_Ratio, K, Mid);
         begin
            if not F.Is_Finite (S) or else S < Eta_S then
               Lo := Mid;
            else
               Hi := Mid;
            end if;
         end;
      end loop;
      return Core.Value (Lo + (Hi - Lo) * F.Half);
   end Polytropic_Efficiency_From_Isentropic;

   function Compression_Power (Work_Per_Mol, Molar_Flow : Real) return F.Result
   is
      Checked : constant F.Result :=
        Then_Positive
          (Positive ("work_per_mol", Work_Per_Mol), "molar_flow", Molar_Flow);
   begin
      return
        (if Checked.Ok
         then Core.Value (Work_Per_Mol * Molar_Flow)
         else Checked);
   end Compression_Power;

   function Compression_Power_Mass
     (Work_Per_Mol, Molar_Mass, Mass_Flow : Real) return F.Result
   is
      Checked : constant F.Result :=
        Then_Positive
          (Then_Positive
             (Positive ("work_per_mol", Work_Per_Mol),
              "molar_mass",
              Molar_Mass),
           "mass_flow",
           Mass_Flow);
   begin
      return
        (if Checked.Ok
         then Core.Value (Work_Per_Mol * Mass_Flow / Molar_Mass)
         else Checked);
   end Compression_Power_Mass;
end Ricemath_Nozzle_Pipeline;
