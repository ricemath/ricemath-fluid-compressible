--  Copyright (c) 2026 Kevin J. Rice
with Ricemath_Isentropic;
with Ricemath_Fanno;

package body Ricemath_Inverse_Support is
   use Ricemath_Fluid_Compressible;
   package I is new Ricemath_Isentropic (Real, F);
   package A is new Ricemath_Fanno (Real, F);
   function Failure
     (Reason : String; Kind : Error_Kind := No_Value) return F.Result
   is (False, Kind, 0, Reason'Length, (Kind, 0, Reason'Length, Reason));
   function Value (X : Real) return F.Result
   is (if F.Is_Finite (X)
       then (True, No_Value, 0, 0, X)
       else Failure ("the result is not a finite value of the type"));
   function Invalid (Name, Reason : String) return F.Result
   is (False,
       Invalid_Input,
       Name'Length,
       Reason'Length,
       (Invalid_Input, Name'Length, Reason'Length, Reason, Name));
   function Solve
     (Evaluate : not null access function (X : Real) return F.Result;
      Target   : Real;
      Branch   : Regime) return F.Result;
   function Solve
     (Evaluate : not null access function (X : Real) return F.Result;
      Target   : Real;
      Branch   : Regime) return F.Result
   is
      type Pair is array (Boolean) of Real;
      X                      : Pair :=
        (if Branch = Subsonic then (0.5, 1.0) else (1.0, 2.0));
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
      for End_Point in Boolean loop
         declare
            R : constant F.Result := Evaluate (X (End_Point));
         begin
            if not R.Ok then
               return R;
            end if;
            Y (End_Point) := R.Value;
         end;
      end loop;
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
         declare
            R : constant F.Result := Evaluate (X (Moving));
         begin
            if not R.Ok then
               return R;
            end if;
            Y (Moving) := R.Value;
         end;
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
         declare
            R : constant F.Result := Evaluate (Point);
         begin
            if not R.Ok then
               return R;
            end if;
            if R.Value = Target then
               return Value (Point);
            end if;
            Residual := R.Value - Target;
         end;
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
     (Gamma, Ratio : Real; Op : Operation; Branch : Regime := Subsonic)
      return F.Result
   is
      Missing        : constant String :=
        (if Op <= Pressure
         then "no finite Mach number of the branch gives the value"
         else "no Mach number gives a ratio below 1");
      C, Q, Exponent : Real;
      function Evaluate (Mach : Real) return F.Result;
      function Evaluate (Mach : Real) return F.Result is
         R : constant F.Result :=
           (if Op = Friction
            then A.Fanno_Friction_Parameter (Gamma, Mach)
            else I.Isentropic_Area_Ratio (Gamma, Mach));
      begin
         if Op /= Friction and then not R.Ok and then R.Kind = No_Value then
            return
              (True,
               No_Value,
               0,
               0,
               (if Op = Area then F.Max else F.From_F64 (IEEE_Bits.Infinity)));
         end if;
         return R;
      end Evaluate;
   begin
      if not F.Is_Finite (Gamma) or else Gamma <= 1.0 then
         return Invalid ("gamma", "must be finite and greater than 1");
      elsif not F.Is_Finite (Ratio) or else Ratio < 0.0 then
         return
           Invalid
             ((if Op = Friction then "value" else "ratio"),
              "must be finite and at least 0");
      end if;
      if (Op >= Stagnation_Temperature or else Op = Total_Pressure)
        and then Ratio < 1.0
      then
         return Failure (Missing);
      end if;
      case Op is
         when Friction | Total_Pressure | Area         =>
            if Ratio = (if Op = Friction then 0.0 else 1.0) then
               return Value (1.0);
            end if;
            if Op = Friction
              and then Branch = Supersonic
              and then Ratio
                       >= (Gamma + 1.0)
                          / (2.0 * Gamma)
                          * F.Ln ((Gamma + 1.0) / (Gamma - 1.0))
                          - 1.0 / Gamma
            then
               return Failure (Missing);
            end if;
            declare
               R : constant F.Result := Solve (Evaluate'Access, Ratio, Branch);
            begin
               if Op = Area and then R.Ok then
                  declare
                     Forward : constant F.Result :=
                       I.Isentropic_Area_Ratio (Gamma, R.Value);
                  begin
                     if not Forward.Ok then
                        return Forward;
                     end if;
                  end;
               end if;
               return R;
            end;

         when Temperature | Pressure                   =>
            C := (Gamma + 1.0) * 0.5;
            if Ratio = 0.0
              or else (Op = Temperature
                       and then Ratio > 1.0
                       and then (Ratio - 1.0) * 2.0 > Gamma - 1.0)
            then
               return Failure (Missing);
            end if;
            Q := Ratio * Ratio;
            return
              Value
                (F.Sqrt
                   ((if Op = Temperature
                     then (C / Ratio - 1.0) * 2.0 / (Gamma - 1.0)
                     else
                       2.0
                       * C
                       / (Q
                          * (1.0
                             + F.Sqrt (1.0 + 2.0 * (Gamma - 1.0) * C / Q))))));

         when Stagnation_Temperature                   =>
            return Value (F.Sqrt ((Ratio - 1.0) * 2.0 / (Gamma - 1.0)));

         when Stagnation_Pressure | Stagnation_Density =>
            Exponent :=
              (if Op = Stagnation_Pressure
               then (Gamma - 1.0) / Gamma
               else Gamma - 1.0)
              * F.Ln (Ratio);
            return Value (F.Sqrt (2.0 / (Gamma - 1.0) * F.Exp_M1 (Exponent)));
      end case;
   end Compute;
end Ricemath_Inverse_Support;
