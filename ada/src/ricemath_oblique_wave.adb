--  Copyright (c) 2026 Kevin J. Rice
with Ricemath_Oblique;
with Ricemath_Prandtl_Meyer;
with Ricemath_Fanno;

package body Ricemath_Oblique_Wave is
   package O is new Ricemath_Oblique (Real, F);
   package P is new Ricemath_Prandtl_Meyer (Real, F);
   package S is new Ricemath_Fanno (Real, F);
   function Oblique_Shock_Wave_Angle
     (Gamma, Mach, Theta : Real; Branch : Shock_Branch) return F.Result
   is
      Checked : constant F.Result :=
        O.Oblique_Shock_Max_Deflection_Wave_Angle (Gamma, Mach);
      function Evaluate (Beta : Real) return Real;
      function Evaluate (Beta : Real) return Real
      is (O.Deflection_Of (Gamma, Mach, Beta));
      function Find is new S.Refine (Evaluate);
      X, Y    : S.Pair;
      Reason  : constant String :=
        "deflection is above the maximum deflection";
   begin
      if not Checked.Ok then
         return Checked;
      elsif not F.Is_Finite (Theta) or else Theta < 0.0 then
         return S.Invalid ("theta", "must be finite and at least 0");
      elsif Theta = 0.0 then
         return
           (if Branch = Weak
            then P.Mach_Angle (Mach)
            else S.Value (F.Frac_Pi_2));
      elsif Theta > Evaluate (Checked.Value) then
         return
           (False,
            No_Value,
            0,
            Reason'Length,
            (No_Value, 0, Reason'Length, Reason));
      end if;
      X :=
        (if Branch = Weak
         then [P.Mach_Angle (Mach).Value, Checked.Value]
         else [Checked.Value, F.Frac_Pi_2]);
      Y := [Evaluate (X (False)), Evaluate (X (True))];
      return Find (Theta, X, Y);
   end Oblique_Shock_Wave_Angle;
end Ricemath_Oblique_Wave;
