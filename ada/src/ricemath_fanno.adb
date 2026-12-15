--  Copyright (c) 2026 Kevin J. Rice
with Ricemath_Isentropic;

package body Ricemath_Fanno is
   use Ricemath_Fluid_Compressible;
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
   function Failure
     (Reason : String; Kind : Solve_Error := No_Value) return F.Result
   is (False, Kind, 0, Reason'Length, (Kind, 0, Reason'Length, Reason));
   function Solve
     (Evaluate : not null access function (X : Real) return Real;
      Target   : Real;
      Branch   : Regime) return F.Result;
   function Solve
     (Evaluate : not null access function (X : Real) return Real;
      Target   : Real;
      Branch   : Regime) return F.Result
   is
      type Pair is array (Boolean) of Real;
      X                      : Pair :=
        (if Branch = Subsonic then [0.5, 1.0] else [1.0, 2.0]);
      Y, G, W                : Pair;
      Moving                 : constant Boolean := Branch = Supersonic;
      Last                   : Integer := 0;
      Old_Width, Prev_Width  : Real := X (True) - X (False);
      Width, Point, Residual : Real;
      Side                   : Boolean;
      function Narrow return Boolean
      is (X (True) - X (False)
          <= 2.0 * F.Epsilon * F.Maximum (abs X (False), abs X (True)));
      function Best return F.Result
      is (Value (X (abs G (False) > abs G (True))));
   begin
      Y := [Evaluate (X (False)), Evaluate (X (True))];
      if F.Is_NaN (Y (False)) or else F.Is_NaN (Y (True)) then
         return Value (F.NaN);
      end if;
      for Step in 1 .. 2201 loop
         exit when
           (Y (False) <= Target and then Target <= Y (True))
           or else (Y (True) <= Target and then Target <= Y (False));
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
      G := [Y (False) - Target, Y (True) - Target];
      W := G;
      Old_Width := X (True) - X (False);
      Prev_Width := Old_Width;
      for End_Point in Boolean loop
         if Y (End_Point) = Target then
            return Value (X (End_Point));
         end if;
      end loop;
      for Step in 1 .. 200 loop
         Width := X (True) - X (False);
         exit when Narrow;
         Point := X (True) - W (True) * (Width / (W (True) - W (False)));
         if not (Point > X (False) and then Point < X (True))
           or else Width > 0.5 * Old_Width
         then
            Point := X (False) + Width * 0.5;
         end if;
         Old_Width := Prev_Width;
         Prev_Width := Width;
         exit when Point <= X (False) or else Point >= X (True);
         Residual := Evaluate (Point);
         if F.Is_NaN (Residual) then
            return Value (F.NaN);
         elsif Residual = Target then
            return Value (Point);
         end if;
         Residual := Residual - Target;
         Side := (Residual < 0.0) /= (G (False) < 0.0);
         X (Side) := Point;
         G (Side) := Residual;
         W (Side) := Residual;
         if Last = Boolean'Pos (Side) + 1 then
            W (not Side) := W (not Side) * 0.5;
         end if;
         Last := Boolean'Pos (Side) + 1;
      end loop;
      if Narrow or else X (False) + (X (True) - X (False)) * 0.5 <= X (False)
      then
         return Best;
      end if;
      return
        Failure
          ("the bracketing solver reached its step limit", No_Convergence);
   end Solve;
   function Compute
     (G, R : Real; Op : Inverse_Operation; Branch : Regime := Subsonic)
      return F.Result
   is
      Missing        : constant String :=
        (if Op <= Pressure
         then "no finite Mach number of the branch gives the value"
         else "no Mach number gives a ratio below 1");
      C, Q, Exponent : Real;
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
   begin
      declare
         Checked : constant F.Result :=
           Inputs (G, R, Name => (if Op = Friction then "value" else "ratio"));
      begin
         if not Checked.Ok then
            return Checked;
         end if;
      end;
      if (Op >= Total_T or else Op = Fanno_P0) and then R < 1.0 then
         return Failure (Missing);
      end if;
      case Op is
         when Friction | Fanno_P0 | Area =>
            if R = (if Op = Friction then 0.0 else 1.0) then
               return Value (1.0);
            end if;
            if Op = Friction
              and then Branch = Supersonic
              and then R
                       >= (G + 1.0)
                          / (2.0 * G)
                          * F.Ln ((G + 1.0) / (G - 1.0))
                          - 1.0 / G
            then
               return Failure (Missing);
            end if;
            declare
               Root : constant F.Result := Solve (Evaluate'Access, R, Branch);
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

         when Temperature | Pressure     =>
            C := (G + 1.0) * 0.5;
            if R = 0.0
              or else (Op = Temperature
                       and then R > 1.0
                       and then (R - 1.0) * 2.0 > G - 1.0)
            then
               return Failure (Missing);
            end if;
            Q := R * R;
            return
              Value
                (F.Sqrt
                   ((if Op = Temperature
                     then (C / R - 1.0) * 2.0 / (G - 1.0)
                     else
                       2.0
                       * C
                       / (Q
                          * (1.0 + F.Sqrt (1.0 + 2.0 * (G - 1.0) * C / Q))))));

         when Total_T                    =>
            return Value (F.Sqrt ((R - 1.0) * 2.0 / (G - 1.0)));

         when Total_P | Total_Rho        =>
            Exponent :=
              (if Op = Total_P then (G - 1.0) / G else G - 1.0) * F.Ln (R);
            return Value (F.Sqrt (2.0 / (G - 1.0) * F.Exp_M1 (Exponent)));
      end case;
   end Compute;
end Ricemath_Fanno;
