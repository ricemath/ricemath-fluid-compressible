--  Copyright (c) 2026 Kevin J. Rice

package body Ricemath_Isentropic is
   use Ricemath_Fluid_Compressible;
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

   function Isentropic_Temperature_Ratio (Gamma, Mach : Real) return F.Result
   is
      Checked : constant F.Result := Inputs (Gamma, Mach);
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      return Value (F.One + Half_Gamma_Minus_One_Mach_Squared (Gamma, Mach));
   end Isentropic_Temperature_Ratio;

   function Isentropic_Pressure_Ratio (Gamma, Mach : Real) return F.Result is
      Checked : constant F.Result := Inputs (Gamma, Mach);
      Q       : Real;
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      Q := Half_Gamma_Minus_One_Mach_Squared (Gamma, Mach);
      return Value (F.Exp (Gamma / (Gamma - F.One) * F.Ln_1p (Q)));
   end Isentropic_Pressure_Ratio;

   function Isentropic_Density_Ratio (Gamma, Mach : Real) return F.Result is
      Checked : constant F.Result := Inputs (Gamma, Mach);
      Q       : Real;
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      Q := Half_Gamma_Minus_One_Mach_Squared (Gamma, Mach);
      return Value (F.Exp (F.Ln_1p (Q) / (Gamma - F.One)));
   end Isentropic_Density_Ratio;

   function Isentropic_Area_Ratio (Gamma, Mach : Real) return F.Result is
      Checked        : constant F.Result :=
        Inputs (Gamma, Mach, Positive => True);
      Gm1, Gp1, D, E : Real;
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      Gm1 := Gamma - F.One;
      Gp1 := Gamma + F.One;
      D := Gm1 * ((Mach - F.One) * (Mach + F.One)) / Gp1;
      E := Gp1 / (Gm1 * F.Two);
      return Value (F.Exp (E * F.Ln_1p (D) - F.Ln (Mach)));
   end Isentropic_Area_Ratio;
end Ricemath_Isentropic;
