--  Copyright (c) 2026 Kevin J. Rice
with Ricemath_Oblique;
with Ricemath_Prandtl_Meyer;
with Ricemath_Fanno;

with Ricemath_Uncertainty;

package body Ricemath_Oblique_Wave is
   package U is new Ricemath_Uncertainty (Real, F);
   package O is new Ricemath_Oblique (Real, F);
   package P is new Ricemath_Prandtl_Meyer (Real, F);
   package S is new Ricemath_Fanno (Real, F);
   function Oblique_Shock_Wave_Angle
     (Gamma, Mach, Theta : Real; Branch : Shock_Branch) return F.Result
   is
      function Inputs return F.Result;
      function Inputs return F.Result
      is (if not F.Is_Finite (Gamma) or else Gamma <= 1.0
          then S.Invalid ("gamma", "must be finite and greater than 1")
          elsif not F.Is_Finite (Mach) or else Mach < 1.0
          then S.Invalid ("mach", "must be finite and at least 1")
          else S.Value (0.0));
      Checked : constant F.Result := Inputs;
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
      end if;
      declare
         Peak : constant F.Result :=
           O.Oblique_Shock_Max_Deflection_Wave_Angle (Gamma, Mach);
      begin
         if not Peak.Ok then
            return Peak;
         elsif Theta > Evaluate (Peak.Value) then
            return
              (False,
               No_Value,
               0,
               Reason'Length,
               (No_Value, 0, Reason'Length, Reason));
         end if;
         X :=
           (if Branch = Weak
            then [P.Mach_Angle (Mach).Value, Peak.Value]
            else [Peak.Value, F.Frac_Pi_2]);
         Y := [Evaluate (X (False)), Evaluate (X (True))];
         return Find (Theta, X, Y);
      end;
   end Oblique_Shock_Wave_Angle;
   No_R : constant F.Correlation (1 .. 0, 1 .. 0) :=
     [others => [others => F.Zero]];

   function Oblique_Shock_Wave_Angle
     (Gamma, Mach, Theta : F.Measured;
      Branch             : Shock_Branch;
      R                  : F.Correlation) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Oblique_Shock_Wave_Angle (V (1), V (2), V (3), Branch));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value, Theta.Value],
           [Gamma.Std_Dev, Mach.Std_Dev, Theta.Std_Dev],
           [1.0, 1.0, 0.0],
           "gamma,mach,theta",
           R);
   end Oblique_Shock_Wave_Angle;

   function Oblique_Shock_Wave_Angle
     (Gamma, Mach, Theta : F.Measured; Branch : Shock_Branch)
      return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Oblique_Shock_Wave_Angle (V (1), V (2), V (3), Branch));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value, Theta.Value],
           [Gamma.Std_Dev, Mach.Std_Dev, Theta.Std_Dev],
           [1.0, 1.0, 0.0],
           "gamma,mach,theta",
           No_R);
   end Oblique_Shock_Wave_Angle;

end Ricemath_Oblique_Wave;
