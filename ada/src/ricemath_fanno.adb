--  Copyright (c) 2026 Kevin J. Rice
with Ricemath_Isentropic;

package body Ricemath_Fanno is
   use Ricemath_Fluid_Compressible;
   package I is new Ricemath_Isentropic (Real, F);
   function Invalid (Name, Reason : String) return F.Result;
   function Invalid (Name, Reason : String) return F.Result is
   begin
      return
        (False,
         Invalid_Input,
         Name'Length,
         Reason'Length,
         (Invalid_Input, Name'Length, Reason'Length, Reason, Name));
   end Invalid;

   function Value (X : Real) return F.Result;
   function Value (X : Real) return F.Result is
      Reason : constant String :=
        "the result is not a finite value of the type";
   begin
      if F.Is_Finite (X) then
         return (True, No_Value, 0, 0, X);
      end if;
      return
        (False,
         No_Value,
         0,
         Reason'Length,
         (No_Value, 0, Reason'Length, Reason));
   end Value;

   function Inputs
     (Gamma, Mach : Real; Positive : Boolean := False) return F.Result;
   function Inputs
     (Gamma, Mach : Real; Positive : Boolean := False) return F.Result is
   begin
      if not F.Is_Finite (Gamma) or else Gamma <= F.One then
         return Invalid ("gamma", "must be finite and greater than 1");
      elsif not F.Is_Finite (Mach)
        or else (if Positive then Mach <= F.Zero else Mach < F.Zero)
      then
         return
           Invalid
             ("mach",
              (if Positive
               then "must be finite and greater than 0"
               else "must be finite and at least 0"));
      end if;
      return (True, No_Value, 0, 0, F.Zero);
   end Inputs;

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

   function Fanno_Total_Pressure_Ratio (Gamma, Mach : Real) return F.Result is
      Checked : constant F.Result := Inputs (Gamma, Mach, True);
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      declare
         Area : constant F.Result := I.Isentropic_Area_Ratio (Gamma, Mach);
      begin
         if not Area.Ok then
            return Area;
         end if;
         return Value (Area.Value);
      end;
   end Fanno_Total_Pressure_Ratio;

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
end Ricemath_Fanno;
