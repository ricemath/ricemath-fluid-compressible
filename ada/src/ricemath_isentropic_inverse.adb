--  Copyright (c) 2026 Kevin J. Rice
with Ricemath_Inverse_Support;
with Ricemath_Isentropic;

package body Ricemath_Isentropic_Inverse is
   use Ricemath_Fluid_Compressible;
   package S is new Ricemath_Inverse_Support (Real, F);
   package I is new Ricemath_Isentropic (Real, F);
   function Checked_Ratio (Gamma, Ratio : Real) return F.Result;
   function Checked_Ratio (Gamma, Ratio : Real) return F.Result is
      R : constant F.Result := S.Inputs (Gamma, Ratio);
   begin
      if not R.Ok then
         return R;
      end if;
      if Ratio < 1.0 then
         return S.Failure (No_Value, "no Mach number gives a ratio below 1");
      end if;
      return R;
   end Checked_Ratio;
   function Isentropic_Mach_From_Temperature_Ratio
     (Gamma, Ratio : Real) return F.Result
   is
      R : constant F.Result := Checked_Ratio (Gamma, Ratio);
   begin
      if not R.Ok then
         return R;
      end if;
      return S.Value (F.Sqrt ((Ratio - 1.0) * 2.0 / (Gamma - 1.0)));
   end Isentropic_Mach_From_Temperature_Ratio;
   function Isentropic_Mach_From_Pressure_Ratio
     (Gamma, Ratio : Real) return F.Result
   is
      R           : constant F.Result := Checked_Ratio (Gamma, Ratio);
      Exponent, Q : Real;
   begin
      if not R.Ok then
         return R;
      end if;
      Exponent := (Gamma - 1.0) / Gamma * F.Ln (Ratio);
      Q := 2.0 / (Gamma - 1.0) * F.Exp_M1 (Exponent);
      return S.Value (F.Sqrt (Q));
   end Isentropic_Mach_From_Pressure_Ratio;
   function Isentropic_Mach_From_Density_Ratio
     (Gamma, Ratio : Real) return F.Result
   is
      R           : constant F.Result := Checked_Ratio (Gamma, Ratio);
      Exponent, Q : Real;
   begin
      if not R.Ok then
         return R;
      end if;
      Exponent := (Gamma - 1.0) * F.Ln (Ratio);
      Q := 2.0 / (Gamma - 1.0) * F.Exp_M1 (Exponent);
      return S.Value (F.Sqrt (Q));
   end Isentropic_Mach_From_Density_Ratio;
   function Isentropic_Mach_From_Area_Ratio
     (Gamma, Ratio : Real; Branch : Regime) return F.Result
   is
      Checked : constant F.Result := Checked_Ratio (Gamma, Ratio);
      function Evaluate (Mach : Real) return F.Result;
      function Evaluate (Mach : Real) return F.Result is
         R : constant F.Result := I.Isentropic_Area_Ratio (Gamma, Mach);
      begin
         if not R.Ok and then R.Kind = No_Value then
            return S.Value (F.Max);
         end if;
         return R;
      end Evaluate;
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      if Ratio = 1.0 then
         return S.Value (1.0);
      end if;
      declare
         R : constant F.Result := S.Solve (Evaluate'Access, Ratio, Branch);
      begin
         if not R.Ok then
            return R;
         end if;
         declare
            Forward : constant F.Result :=
              I.Isentropic_Area_Ratio (Gamma, R.Value);
         begin
            if not Forward.Ok then
               return Forward;
            end if;
         end;
         return S.Value (R.Value);
      end;
   end Isentropic_Mach_From_Area_Ratio;
end Ricemath_Isentropic_Inverse;
