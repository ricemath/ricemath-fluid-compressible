--  Copyright (c) 2026 Kevin J. Rice
with Ricemath_Inverse_Support;
with Ricemath_Isentropic;
with Ricemath_Fanno;

package body Ricemath_Fanno_Inverse is
   use Ricemath_Fluid_Compressible;
   package S is new Ricemath_Inverse_Support (Real, F);
   package I is new Ricemath_Isentropic (Real, F);
   package A is new Ricemath_Fanno (Real, F);
   function Missing return F.Result
   is (S.Failure
         (No_Value, "no finite Mach number of the branch gives the value"));
   function Fanno_Mach_From_Friction_Parameter
     (Gamma, Value : Real; Branch : Regime) return F.Result
   is
      Checked : constant F.Result := S.Inputs (Gamma, Value, "value");
      Limit   : Real;
      function Evaluate (Mach : Real) return F.Result;
      function Evaluate (Mach : Real) return F.Result
      is (A.Fanno_Friction_Parameter (Gamma, Mach));
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      if Value = 0.0 then
         return S.Value (1.0);
      end if;
      if Branch = Supersonic then
         Limit :=
           (Gamma + 1.0)
           / (2.0 * Gamma)
           * F.Ln ((Gamma + 1.0) / (Gamma - 1.0))
           - 1.0 / Gamma;
         if Value >= Limit then
            return Missing;
         end if;
      end if;
      return S.Solve (Evaluate'Access, Value, Branch);
   end Fanno_Mach_From_Friction_Parameter;
   function Fanno_Mach_From_Total_Pressure_Ratio
     (Gamma, Ratio : Real; Branch : Regime) return F.Result
   is
      Checked : constant F.Result := S.Inputs (Gamma, Ratio);
      function Evaluate (Mach : Real) return F.Result;
      function Evaluate (Mach : Real) return F.Result is
         R : constant F.Result := I.Isentropic_Area_Ratio (Gamma, Mach);
      begin
         if not R.Ok and then R.Kind = No_Value then
            return (True, No_Value, 0, 0, F.From_F64 (IEEE_Bits.Infinity));
         end if;
         return R;
      end Evaluate;
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      if Ratio < 1.0 then
         return Missing;
      end if;
      if Ratio = 1.0 then
         return S.Value (1.0);
      end if;
      return S.Solve (Evaluate'Access, Ratio, Branch);
   end Fanno_Mach_From_Total_Pressure_Ratio;
   function Fanno_Mach_From_Temperature_Ratio
     (Gamma, Ratio : Real) return F.Result
   is
      Checked : constant F.Result := S.Inputs (Gamma, Ratio);
      C       : Real;
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      C := (Gamma + 1.0) * 0.5;
      if Ratio = 0.0
        or else (Ratio > 1.0 and then (Ratio - 1.0) * 2.0 > Gamma - 1.0)
      then
         return Missing;
      end if;
      return S.Value (F.Sqrt ((C / Ratio - 1.0) * 2.0 / (Gamma - 1.0)));
   end Fanno_Mach_From_Temperature_Ratio;
   function Fanno_Mach_From_Pressure_Ratio
     (Gamma, Ratio : Real) return F.Result
   is
      Checked    : constant F.Result := S.Inputs (Gamma, Ratio);
      C, Squared : Real;
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      if Ratio = 0.0 then
         return Missing;
      end if;
      C := (Gamma + 1.0) * 0.5;
      Squared := Ratio * Ratio;
      return
        S.Value
          (F.Sqrt
             (2.0
              * C
              / (Squared
                 * (1.0 + F.Sqrt (1.0 + 2.0 * (Gamma - 1.0) * C / Squared)))));
   end Fanno_Mach_From_Pressure_Ratio;
end Ricemath_Fanno_Inverse;
