--  Copyright (c) 2026 Kevin J. Rice

with Ricemath_Uncertainty;

package body Ricemath_Isentropic is
   use Ricemath_Fluid_Compressible;
   package U is new Ricemath_Uncertainty (Real, F);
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

   type Which is (Temperature, Pressure, Density, Area);

   function Measured_Call
     (Plain       : F.Result;
      Kind        : Which;
      Gamma, Mach : F.Measured;
      R           : F.Correlation) return F.Measured_Result;
   function Measured_Call
     (Plain       : F.Result;
      Kind        : Which;
      Gamma, Mach : F.Measured;
      R           : F.Correlation) return F.Measured_Result
   is
      function Fail (E : F.Result) return F.Measured_Result
      is (False, E.Kind, E.Name_Length, E.Reason_Length, 0, E.Failure);
      Gm1     : constant Real := Gamma.Value - F.One;
      M2      : constant Real := Mach.Value * Mach.Value;
      Q       : constant Real := Gm1 * M2 * F.Half;
      L1q     : Real;
      Dg, Dm  : Real;
      Check_G : constant F.Result := U.Check_Std_Dev ("gamma", Gamma.Std_Dev);
      Check_M : constant F.Result := U.Check_Std_Dev ("mach", Mach.Std_Dev);
   begin
      if not Plain.Ok then
         return Fail (Plain);
      end if;
      if not Check_G.Ok then
         return Fail (Check_G);
      elsif not Check_M.Ok then
         return Fail (Check_M);
      end if;
      L1q := F.Ln_1p (Q);
      case Kind is
         when Temperature =>
            Dg := M2 * F.Half;
            Dm := Gm1 * Mach.Value;

         when Pressure    =>
            Dg :=
              Plain.Value
              * (-L1q / (Gm1 * Gm1)
                 + Gamma.Value / Gm1 * (M2 * F.Half) / (F.One + Q));
            Dm := Plain.Value * (Gamma.Value * Mach.Value / (F.One + Q));

         when Density     =>
            Dg :=
              Plain.Value
              * (-L1q / (Gm1 * Gm1) + (M2 * F.Half) / (Gm1 * (F.One + Q)));
            Dm := Plain.Value * (Mach.Value / (F.One + Q));

         when Area        =>
            declare
               Gp1 : constant Real := Gamma.Value + F.One;
               D   : constant Real := Gm1 * (M2 - F.One) / Gp1;
               E   : constant Real := Gp1 / (Gm1 * F.Two);
               Dd  : constant Real := F.Two * (M2 - F.One) / (Gp1 * Gp1);
            begin
               Dg :=
                 Plain.Value
                 * (-F.Ln_1p (D) / (Gm1 * Gm1) + E * Dd / (F.One + D));
               Dm :=
                 Plain.Value
                 * (E
                    * (F.Two * Gm1 * Mach.Value / Gp1)
                    / (F.One + D)
                    - F.One / Mach.Value);
            end;
      end case;
      return
        U.Build
          (Plain.Value,
           [Dg, Dm],
           [Gamma.Std_Dev, Mach.Std_Dev],
           "gamma,mach",
           [F.One, F.Zero],
           [Gamma.Value, Mach.Value],
           R);
   end Measured_Call;

   No_R : constant F.Correlation (1 .. 0, 1 .. 0) :=
     [others => [others => F.Zero]];

   function Isentropic_Temperature_Ratio
     (Gamma, Mach : F.Measured) return F.Measured_Result
   is (Measured_Call
         (Isentropic_Temperature_Ratio (Gamma.Value, Mach.Value),
          Temperature,
          Gamma,
          Mach,
          No_R));

   function Isentropic_Temperature_Ratio
     (Gamma, Mach : F.Measured; R : F.Correlation) return F.Measured_Result
   is (Measured_Call
         (Isentropic_Temperature_Ratio (Gamma.Value, Mach.Value),
          Temperature,
          Gamma,
          Mach,
          R));

   function Isentropic_Pressure_Ratio
     (Gamma, Mach : F.Measured) return F.Measured_Result
   is (Measured_Call
         (Isentropic_Pressure_Ratio (Gamma.Value, Mach.Value),
          Pressure,
          Gamma,
          Mach,
          No_R));

   function Isentropic_Pressure_Ratio
     (Gamma, Mach : F.Measured; R : F.Correlation) return F.Measured_Result
   is (Measured_Call
         (Isentropic_Pressure_Ratio (Gamma.Value, Mach.Value),
          Pressure,
          Gamma,
          Mach,
          R));

   function Isentropic_Density_Ratio
     (Gamma, Mach : F.Measured) return F.Measured_Result
   is (Measured_Call
         (Isentropic_Density_Ratio (Gamma.Value, Mach.Value),
          Density,
          Gamma,
          Mach,
          No_R));

   function Isentropic_Density_Ratio
     (Gamma, Mach : F.Measured; R : F.Correlation) return F.Measured_Result
   is (Measured_Call
         (Isentropic_Density_Ratio (Gamma.Value, Mach.Value),
          Density,
          Gamma,
          Mach,
          R));

   function Isentropic_Area_Ratio
     (Gamma, Mach : F.Measured) return F.Measured_Result
   is (Measured_Call
         (Isentropic_Area_Ratio (Gamma.Value, Mach.Value),
          Area,
          Gamma,
          Mach,
          No_R));

   function Isentropic_Area_Ratio
     (Gamma, Mach : F.Measured; R : F.Correlation) return F.Measured_Result
   is (Measured_Call
         (Isentropic_Area_Ratio (Gamma.Value, Mach.Value),
          Area,
          Gamma,
          Mach,
          R));
end Ricemath_Isentropic;
