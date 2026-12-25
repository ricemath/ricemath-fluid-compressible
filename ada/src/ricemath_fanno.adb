--  Copyright (c) 2026 Kevin J. Rice
with Ricemath_Isentropic;

with Ricemath_Uncertainty;

package body Ricemath_Fanno is
   package U is new Ricemath_Uncertainty (Real, F);
   package U is new Ricemath_Uncertainty (Real, F);
   package I is new Ricemath_Isentropic (Real, F);
   function Invalid (Name, Reason : String) return F.Result
   is (False,
       Invalid_Input,
       Name'Length,
       Reason'Length,
       (Invalid_Input, Name'Length, Reason'Length, Reason, Name));
   Nonfinite : constant String :=
     "the result is not a finite value of the type";
   function Value (X : Real) return F.Result
   is (if F.Is_Finite (X)
       then (True, No_Value, 0, 0, X)
       else
         (False,
          No_Value,
          0,
          Nonfinite'Length,
          (No_Value, 0, Nonfinite'Length, Nonfinite)));
   function Inputs
     (Gamma, Mach : Real; Positive : Boolean := False; Name : String := "mach")
      return F.Result
   is (if not F.Is_Finite (Gamma) or else Gamma <= F.One
       then Invalid ("gamma", "must be finite and greater than 1")
       elsif not F.Is_Finite (Mach)
         or else (if Positive then Mach <= F.Zero else Mach < F.Zero)
       then
         Invalid
           (Name,
            (if Positive
             then "must be finite and greater than 0"
             else "must be finite and at least 0"))
       else (True, No_Value, 0, 0, F.Zero));
   function Half_Gamma_Minus_One_Mach_Squared (Gamma, Mach : Real) return Real
   is ((Gamma - F.One) * Mach * Mach * F.Half);
   function Fanno_Temperature_Ratio (Gamma, Mach : Real) return F.Result is
      Checked : constant F.Result := Inputs (Gamma, Mach, False);
      C, Q    : Real;
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      C := (Gamma + F.One) * F.Half;
      Q := Half_Gamma_Minus_One_Mach_Squared (Gamma, Mach);
      return Value (C / (F.One + Q));
   end Fanno_Temperature_Ratio;
   function Fanno_Pressure_Ratio (Gamma, Mach : Real) return F.Result is
      Checked : constant F.Result := Inputs (Gamma, Mach, True);
      C, Q    : Real;
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      C := (Gamma + F.One) * F.Half;
      Q := Half_Gamma_Minus_One_Mach_Squared (Gamma, Mach);
      return Value (F.Sqrt (C / (F.One + Q)) / Mach);
   end Fanno_Pressure_Ratio;
   function Fanno_Density_Ratio (Gamma, Mach : Real) return F.Result is
      Checked : constant F.Result := Inputs (Gamma, Mach, True);
      C, H, R : Real;
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      C := (Gamma + F.One) * F.Half;
      H := (Gamma - F.One) * F.Half;
      R := F.One / (Mach * Mach);
      return Value (F.Sqrt ((R + H) / C));
   end Fanno_Density_Ratio;
   function Fanno_Velocity_Ratio (Gamma, Mach : Real) return F.Result is
      Checked : constant F.Result := Inputs (Gamma, Mach, False);
      C, H, R : Real;
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      C := (Gamma + F.One) * F.Half;
      H := (Gamma - F.One) * F.Half;
      R := F.One / (Mach * Mach);
      return Value (F.Sqrt (C / (R + H)));
   end Fanno_Velocity_Ratio;
   function Fanno_Total_Pressure_Ratio (Gamma, Mach : Real) return F.Result
   renames I.Isentropic_Area_Ratio;
   function Log_Remainder (U : Real) return Real;
   function Log_Remainder (U : Real) return Real is
      Power : Real := -U * U;
      Sum   : Real := Power * F.Half;
      Term  : Real;
   begin
      for N in 3 .. 80 loop
         Power := -Power * U;
         Term := Power / Real (Long_Float (N));
         Sum := Sum + Term;
         exit when abs Term <= F.Epsilon * abs Sum;
      end loop;
      return Sum;
   end Log_Remainder;
   function Fanno_Friction_Parameter (Gamma, Mach : Real) return F.Result is
      Checked                      : constant F.Result :=
        Inputs (Gamma, Mach, True);
      C, H, R, U, Wr, Q, W, Result : Real;
      Large_Mach_64                : constant Long_Float := 1.0E4;
      Quarter_64                   : constant Long_Float := 0.25;
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      C := (Gamma + F.One) * F.Half;
      H := (Gamma - F.One) * F.Half;
      R := F.One / (Mach * Mach);
      if Mach <= Real (Large_Mach_64) then
         Q := Half_Gamma_Minus_One_Mach_Squared (Gamma, Mach);
         W := (Mach - F.One) * (Mach + F.One);
         U := W / (F.One + Q);
         Wr := W / (Mach * Mach);
      else
         U := (F.One - R) / (R + H);
         Wr := F.One - R;
      end if;
      if abs U <= Real (Quarter_64) then
         Result :=
           (Gamma + F.One)
           / (F.Two * Gamma)
           * Log_Remainder (U)
           + U * Wr / Gamma;
      else
         Result :=
           ((Gamma + F.One)
            * (F.Ln (C) - F.Ln (R + H))
            - U * ((Gamma - F.One) + F.Two * R))
           / (F.Two * Gamma);
      end if;
      return Value (Result);
   end Fanno_Friction_Parameter;
   subtype Solve_Error is Error_Kind range No_Value .. No_Convergence;
   function Failure
     (Reason : String; Kind : Solve_Error := No_Value) return F.Result
   is (False, Kind, 0, Reason'Length, (Kind, 0, Reason'Length, Reason));
   L         : constant Boolean := False;
   H         : constant Boolean := True;
   function Refine (Target : Real; X : in out Pair; Y : Pair) return F.Result
   is
      G, W                   : Pair := [Y (L) - Target, Y (H) - Target];
      Last                   : Integer := 0;
      Old_Width, Prev_Width  : Real := X (H) - X (L);
      Width, Point, Residual : Real;
      Side                   : Boolean;
      function Narrow return Boolean
      is (X (H) - X (L) <= 2.0 * F.Epsilon * F.Maximum (abs X (L), abs X (H)));
      function Best return F.Result
      is (Value (X (abs G (L) > abs G (H))));
   begin
      if G (L) = 0.0 or else G (H) = 0.0 then
         return Best;
      end if;
      for Step in 1 .. 200 loop
         Width := X (H) - X (L);
         exit when Narrow;
         Point := X (H) - W (H) * (Width / (W (H) - W (L)));
         if not (Point > X (L) and then Point < X (H))
           or else Width > 0.5 * Old_Width
         then
            Point := X (L) + Width * 0.5;
         end if;
         Old_Width := Prev_Width;
         Prev_Width := Width;
         exit when Point <= X (L) or else Point >= X (H);
         Residual := Evaluate (Point);
         if F.Is_NaN (Residual) then
            return Value (F.NaN);
         elsif Residual = Target then
            return Value (Point);
         end if;
         Residual := Residual - Target;
         Side := (Residual < 0.0) /= (G (L) < 0.0);
         X (Side) := Point;
         G (Side) := Residual;
         W (Side) := Residual;
         if Last = Boolean'Pos (Side) + 1 then
            W (not Side) := W (not Side) * 0.5;
         end if;
         Last := Boolean'Pos (Side) + 1;
      end loop;
      if Narrow or else X (L) + (X (H) - X (L)) * 0.5 <= X (L) then
         return Best;
      end if;
      return
        Failure
          ("the bracketing solver reached its step limit", No_Convergence);
   end Refine;
   function Solve (Target : Real; Branch : Regime) return F.Result is
      function Finish is new Refine (Evaluate);
      X      : Pair := (if Branch = Subsonic then [0.5, 1.0] else [1.0, 2.0]);
      Y      : Pair;
      Moving : constant Boolean := Branch = Supersonic;
   begin
      Y := [Evaluate (X (L)), Evaluate (X (H))];
      if F.Is_NaN (Y (L)) or else F.Is_NaN (Y (H)) then
         return Value (F.NaN);
      end if;
      for Step in 1 .. 2201 loop
         exit when
           (Y (L) <= Target and then Target <= Y (H))
           or else (Y (H) <= Target and then Target <= Y (L));
         X (not Moving) := X (Moving);
         Y (not Moving) := Y (Moving);
         X (Moving) := X (Moving) * (if Moving then 2.0 else 0.5);
         if Step > 2200
           or else not F.Is_Finite (X (Moving))
           or else X (Moving) = 0.0
         then
            return Failure ("no value of the branch gives the target");
         end if;
         Y (Moving) := Evaluate (X (Moving));
         if F.Is_NaN (Y (Moving)) then
            return Value (F.NaN);
         end if;
      end loop;
      return Finish (Target, X, Y);
   end Solve;
   function Branch_Mach
     (G, R : Real; Op : Inverse_Kind; Branch : Regime) return F.Result;
   function Branch_Mach
     (G, R : Real; Op : Inverse_Kind; Branch : Regime) return F.Result
   is
      Limit : constant Real :=
        (G + 1.0) / (2.0 * G) * F.Ln ((G + 1.0) / (G - 1.0)) - 1.0 / G;
      function Evaluate (Mach : Real) return Real;
      function Evaluate (Mach : Real) return Real is
         Y : constant F.Result :=
           (if Op = Friction
            then Fanno_Friction_Parameter (G, Mach)
            else I.Isentropic_Area_Ratio (G, Mach));
      begin
         return
           (if Y.Ok
            then Y.Value
            elsif Op = Friction
            then F.NaN
            elsif Op = Area
            then F.Max
            else F.From_F64 (IEEE_Bits.Infinity));
      end Evaluate;
      function Find is new Solve (Evaluate);
   begin
      if R = (if Op = Friction then 0.0 else 1.0) then
         return Value (1.0);
      elsif Op = Friction and then Branch = Supersonic and then R >= Limit then
         return
           Failure ("no finite Mach number of the branch gives the value");
      end if;
      declare
         Root : constant F.Result := Find (R, Branch);
      begin
         if not Root.Ok or else Op /= Area then
            return Root;
         end if;
         declare
            Forward : constant F.Result :=
              I.Isentropic_Area_Ratio (G, Root.Value);
         begin
            return (if Forward.Ok then Root else Forward);
         end;
      end;
   end Branch_Mach;
   function Compute
     (G, R : Real; Op : Inverse_Kind; Branch : Regime := Subsonic)
      return F.Result
   is
      Checked : constant F.Result :=
        Inputs (G, R, Name => (if Op = Friction then "value" else "ratio"));
      C, Q, E : Real;
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      if ((Op >= Total_T or else Op = P0) and then R < 1.0)
        or else ((Op = Temp or else Op = Press) and then R = 0.0)
        or else (Op = Temp and then R > 1.0 and then (R - 1.0) * 2.0 > G - 1.0)
      then
         return
           Failure
             ((if Op <= Press
               then "no finite Mach number of the branch gives the value"
               else "no Mach number gives a ratio below 1"));
      end if;
      C := (G + 1.0) * 0.5;
      if Op = Friction or else Op = P0 or else Op = Area then
         return Branch_Mach (G, R, Op, Branch);
      elsif Op = Temp then
         Q := (C / R - 1.0) * 2.0 / (G - 1.0);
      elsif Op = Press then
         Q := R * R;
         Q := 2.0 * C / (Q * (1.0 + F.Sqrt (1.0 + 2.0 * (G - 1.0) * C / Q)));
      elsif Op = Total_T then
         Q := (R - 1.0) * 2.0 / (G - 1.0);
      else
         E := (if Op = Total_P then (G - 1.0) / G else G - 1.0) * F.Ln (R);
         Q := 2.0 / (G - 1.0) * F.Exp_M1 (E);
      end if;
      return Value (F.Sqrt (Q));
   end Compute;

   No_R : constant F.Correlation (1 .. 0, 1 .. 0) :=
     [others => [others => F.Zero]];

   function Fanno_Temperature_Ratio
     (Gamma, Mach : F.Measured; R : F.Correlation) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Fanno_Temperature_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value],
           [Gamma.Std_Dev, Mach.Std_Dev],
           [1.0, 0.0],
           "gamma,mach",
           R);
   end Fanno_Temperature_Ratio;

   function Fanno_Temperature_Ratio
     (Gamma, Mach : F.Measured) return F.Measured_Result
   is (Fanno_Temperature_Ratio (Gamma, Mach, No_R));

   function Fanno_Pressure_Ratio
     (Gamma, Mach : F.Measured; R : F.Correlation) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Fanno_Pressure_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value],
           [Gamma.Std_Dev, Mach.Std_Dev],
           [1.0, 0.0],
           "gamma,mach",
           R);
   end Fanno_Pressure_Ratio;

   function Fanno_Pressure_Ratio
     (Gamma, Mach : F.Measured) return F.Measured_Result
   is (Fanno_Pressure_Ratio (Gamma, Mach, No_R));

   function Fanno_Density_Ratio
     (Gamma, Mach : F.Measured; R : F.Correlation) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Fanno_Density_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value],
           [Gamma.Std_Dev, Mach.Std_Dev],
           [1.0, 0.0],
           "gamma,mach",
           R);
   end Fanno_Density_Ratio;

   function Fanno_Density_Ratio
     (Gamma, Mach : F.Measured) return F.Measured_Result
   is (Fanno_Density_Ratio (Gamma, Mach, No_R));

   function Fanno_Velocity_Ratio
     (Gamma, Mach : F.Measured; R : F.Correlation) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Fanno_Velocity_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value],
           [Gamma.Std_Dev, Mach.Std_Dev],
           [1.0, 0.0],
           "gamma,mach",
           R);
   end Fanno_Velocity_Ratio;

   function Fanno_Velocity_Ratio
     (Gamma, Mach : F.Measured) return F.Measured_Result
   is (Fanno_Velocity_Ratio (Gamma, Mach, No_R));

   function Fanno_Total_Pressure_Ratio
     (Gamma, Mach : F.Measured; R : F.Correlation) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Fanno_Total_Pressure_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value],
           [Gamma.Std_Dev, Mach.Std_Dev],
           [1.0, 0.0],
           "gamma,mach",
           R);
   end Fanno_Total_Pressure_Ratio;

   function Fanno_Total_Pressure_Ratio
     (Gamma, Mach : F.Measured) return F.Measured_Result
   is (Fanno_Total_Pressure_Ratio (Gamma, Mach, No_R));

   function Fanno_Friction_Parameter
     (Gamma, Mach : F.Measured; R : F.Correlation) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Fanno_Friction_Parameter (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value],
           [Gamma.Std_Dev, Mach.Std_Dev],
           [1.0, 0.0],
           "gamma,mach",
           R);
   end Fanno_Friction_Parameter;

   function Fanno_Friction_Parameter
     (Gamma, Mach : F.Measured) return F.Measured_Result
   is (Fanno_Friction_Parameter (Gamma, Mach, No_R));

   No_R : constant F.Correlation (1 .. 0, 1 .. 0) :=
     [others => [others => F.Zero]];

   function Fanno_Temperature_Ratio
     (Gamma, Mach : F.Measured; R : F.Correlation) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Fanno_Temperature_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value],
           [Gamma.Std_Dev, Mach.Std_Dev],
           [1.0, 0.0],
           "gamma,mach",
           R);
   end Fanno_Temperature_Ratio;

   function Fanno_Temperature_Ratio
     (Gamma, Mach : F.Measured) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Fanno_Temperature_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value],
           [Gamma.Std_Dev, Mach.Std_Dev],
           [1.0, 0.0],
           "gamma,mach",
           No_R);
   end Fanno_Temperature_Ratio;

   function Fanno_Pressure_Ratio
     (Gamma, Mach : F.Measured; R : F.Correlation) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Fanno_Pressure_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value],
           [Gamma.Std_Dev, Mach.Std_Dev],
           [1.0, 0.0],
           "gamma,mach",
           R);
   end Fanno_Pressure_Ratio;

   function Fanno_Pressure_Ratio
     (Gamma, Mach : F.Measured) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Fanno_Pressure_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value],
           [Gamma.Std_Dev, Mach.Std_Dev],
           [1.0, 0.0],
           "gamma,mach",
           No_R);
   end Fanno_Pressure_Ratio;

   function Fanno_Density_Ratio
     (Gamma, Mach : F.Measured; R : F.Correlation) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Fanno_Density_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value],
           [Gamma.Std_Dev, Mach.Std_Dev],
           [1.0, 0.0],
           "gamma,mach",
           R);
   end Fanno_Density_Ratio;

   function Fanno_Density_Ratio
     (Gamma, Mach : F.Measured) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Fanno_Density_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value],
           [Gamma.Std_Dev, Mach.Std_Dev],
           [1.0, 0.0],
           "gamma,mach",
           No_R);
   end Fanno_Density_Ratio;

   function Fanno_Velocity_Ratio
     (Gamma, Mach : F.Measured; R : F.Correlation) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Fanno_Velocity_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value],
           [Gamma.Std_Dev, Mach.Std_Dev],
           [1.0, 0.0],
           "gamma,mach",
           R);
   end Fanno_Velocity_Ratio;

   function Fanno_Velocity_Ratio
     (Gamma, Mach : F.Measured) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Fanno_Velocity_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value],
           [Gamma.Std_Dev, Mach.Std_Dev],
           [1.0, 0.0],
           "gamma,mach",
           No_R);
   end Fanno_Velocity_Ratio;

   function Fanno_Total_Pressure_Ratio
     (Gamma, Mach : F.Measured; R : F.Correlation) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Fanno_Total_Pressure_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value],
           [Gamma.Std_Dev, Mach.Std_Dev],
           [1.0, 0.0],
           "gamma,mach",
           R);
   end Fanno_Total_Pressure_Ratio;

   function Fanno_Total_Pressure_Ratio
     (Gamma, Mach : F.Measured) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Fanno_Total_Pressure_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value],
           [Gamma.Std_Dev, Mach.Std_Dev],
           [1.0, 0.0],
           "gamma,mach",
           No_R);
   end Fanno_Total_Pressure_Ratio;

   function Fanno_Friction_Parameter
     (Gamma, Mach : F.Measured; R : F.Correlation) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Fanno_Friction_Parameter (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value],
           [Gamma.Std_Dev, Mach.Std_Dev],
           [1.0, 0.0],
           "gamma,mach",
           R);
   end Fanno_Friction_Parameter;

   function Fanno_Friction_Parameter
     (Gamma, Mach : F.Measured) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Fanno_Friction_Parameter (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value],
           [Gamma.Std_Dev, Mach.Std_Dev],
           [1.0, 0.0],
           "gamma,mach",
           No_R);
   end Fanno_Friction_Parameter;
end Ricemath_Fanno;
