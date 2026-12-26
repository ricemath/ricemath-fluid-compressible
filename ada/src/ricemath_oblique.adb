--  Copyright (c) 2026 Kevin J. Rice
with Ricemath_Fanno;

with Ricemath_Uncertainty;

package body Ricemath_Oblique is
   package U is new Ricemath_Uncertainty (Real, F);
   package Shared is new Ricemath_Fanno (Real, F);
   function Inputs (G, M : Real) return F.Result;
   function Inputs (G, M : Real) return F.Result
   is (if not F.Is_Finite (G) or else G <= 1.0
       then Shared.Invalid ("gamma", "must be finite and greater than 1")
       elsif not F.Is_Finite (M) or else M < 1.0
       then Shared.Invalid ("mach", "must be finite and at least 1")
       else Shared.Value (0.0));
   function Deflection_Of (Gamma, Mach, Beta : Real) return Real is
      S  : constant Real := F.Sin (Beta);
      C  : constant Real := F.Cos (Beta);
      Mn : constant Real := Mach * S;
   begin
      return
        F.Atan2
          (2.0 * C * ((Mn - 1.0) * (Mn + 1.0)),
           S * (Mach * Mach * (Gamma + (C - S) * (C + S)) + 2.0));
   end Deflection_Of;
   function Check_Shock (G, M, B : Real) return F.Result;
   function Check_Shock (G, M, B : Real) return F.Result is
      Checked : constant F.Result := Inputs (G, M);
      Reason  : constant String := "wave angle is below the Mach angle";
   begin
      if not Checked.Ok then
         return Checked;
      elsif not F.Is_Finite (B) or else B <= 0.0 or else B > F.Frac_Pi_2 then
         return
           Shared.Invalid
             ("beta", "must be finite, greater than 0 and at most pi / 2");
      elsif M * F.Sin (B) < 1.0 then
         return
           (False,
            No_Value,
            0,
            Reason'Length,
            (No_Value, 0, Reason'Length, Reason));
      end if;
      return Checked;
   end Check_Shock;
   function Oblique_Shock_Deflection (Gamma, Mach, Beta : Real) return F.Result
   is
      Checked : constant F.Result := Check_Shock (Gamma, Mach, Beta);
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      return Shared.Value (Deflection_Of (Gamma, Mach, Beta));
   end Oblique_Shock_Deflection;
   function Oblique_Shock_Downstream_Mach
     (Gamma, Mach, Beta : Real) return F.Result
   is
      Checked                     : constant F.Result :=
        Check_Shock (Gamma, Mach, Beta);
      S, C, Mn, Rn, D, Difference : Real;
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      S := F.Sin (Beta);
      C := F.Cos (Beta);
      Mn := Mach * S;
      Rn := 1.0 / (Mn * Mn);
      D := Gamma - 1.0;
      Difference := F.Atan2 (S * (D + 2.0 * Rn), C * (Gamma + 1.0));
      return
        Shared.Value
          (F.Sqrt ((2.0 * Rn + D) / (2.0 * Gamma - D * Rn))
           / F.Sin (Difference));
   end Oblique_Shock_Downstream_Mach;
   function Critical (G, M : Real; Sonic, Wave : Boolean) return F.Result;
   function Critical (G, M : Real; Sonic, Wave : Boolean) return F.Result is
      Checked                                             :
        constant F.Result := Inputs (G, M);
      X, W, D, C, Root, A, Frac, Om, S2, Beta, Ms1, Theta : Real;
      Three                                               : constant Real :=
        F.From_F64 (3.0);
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      X := M * M;
      W := (M - 1.0) * (M + 1.0);
      D := G - 1.0;
      C := G + 1.0;
      if Sonic then
         Root :=
           F.Sqrt
             (C * ((C * X - 2.0 * (Three - G)) * X + G + F.From_F64 (9.0)));
         A := (Three * G - 1.0) * X + (Three - G);
      else
         Root :=
           F.Sqrt
             (C * ((C * X + F.From_F64 (8.0) * D) * X + F.From_F64 (16.0)));
         A := (Three * G - 1.0) * X + F.From_F64 (4.0);
      end if;
      if not F.Is_Finite (Root) then
         --  X * X overflowed: factor X out of the root and use R = 1 / X.
         declare
            R    : constant Real := 1.0 / X;
            Nine : constant Real := F.From_F64 (9.0);
         begin
            if Sonic then
               Root :=
                 X
                 * F.Sqrt
                     (C * ((C - 2.0 * (Three - G) * R) + (G + Nine) * R * R));
            else
               Root :=
                 X
                 * F.Sqrt
                     (C
                      * ((C + F.From_F64 (8.0) * D * R)
                         + F.From_F64 (16.0) * R * R));
            end if;
         end;
      end if;
      Frac := 2.0 * (D * X + 2.0) / (A + Root);
      Om := W * Frac / X;
      S2 := 1.0 - Om;
      Beta := F.Atan2 (F.Sqrt (S2), F.Sqrt (Om));
      Ms1 := W * (1.0 - Frac);
      Theta :=
        F.Atan2
          (2.0 * F.Sqrt (Om) * Ms1, F.Sqrt (S2) * (X * (D + 2.0 * Om) + 2.0));
      return Shared.Value ((if Wave then Beta else Theta));
   end Critical;
   function Oblique_Shock_Max_Deflection (Gamma, Mach : Real) return F.Result
   is (Critical (Gamma, Mach, False, False));
   function Oblique_Shock_Max_Deflection_Wave_Angle
     (Gamma, Mach : Real) return F.Result
   is (Critical (Gamma, Mach, False, True));
   function Oblique_Shock_Sonic_Wave_Angle (Gamma, Mach : Real) return F.Result
   is (Critical (Gamma, Mach, True, True));
   function Oblique_Shock_Sonic_Deflection (Gamma, Mach : Real) return F.Result
   is (Critical (Gamma, Mach, True, False));
   No_R : constant F.Correlation (1 .. 0, 1 .. 0) :=
     [others => [others => F.Zero]];

   function Oblique_Shock_Deflection
     (Gamma, Mach, Beta : F.Measured; R : F.Correlation)
      return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Oblique_Shock_Deflection (V (1), V (2), V (3)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value, Beta.Value],
           [Gamma.Std_Dev, Mach.Std_Dev, Beta.Std_Dev],
           [1.0, 1.0, 0.0],
           "gamma,mach,beta",
           R);
   end Oblique_Shock_Deflection;

   function Oblique_Shock_Deflection
     (Gamma, Mach, Beta : F.Measured) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Oblique_Shock_Deflection (V (1), V (2), V (3)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value, Beta.Value],
           [Gamma.Std_Dev, Mach.Std_Dev, Beta.Std_Dev],
           [1.0, 1.0, 0.0],
           "gamma,mach,beta",
           No_R);
   end Oblique_Shock_Deflection;

   function Oblique_Shock_Downstream_Mach
     (Gamma, Mach, Beta : F.Measured; R : F.Correlation)
      return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Oblique_Shock_Downstream_Mach (V (1), V (2), V (3)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value, Beta.Value],
           [Gamma.Std_Dev, Mach.Std_Dev, Beta.Std_Dev],
           [1.0, 1.0, 0.0],
           "gamma,mach,beta",
           R);
   end Oblique_Shock_Downstream_Mach;

   function Oblique_Shock_Downstream_Mach
     (Gamma, Mach, Beta : F.Measured) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Oblique_Shock_Downstream_Mach (V (1), V (2), V (3)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value, Beta.Value],
           [Gamma.Std_Dev, Mach.Std_Dev, Beta.Std_Dev],
           [1.0, 1.0, 0.0],
           "gamma,mach,beta",
           No_R);
   end Oblique_Shock_Downstream_Mach;

   function Oblique_Shock_Max_Deflection
     (Gamma, Mach : F.Measured; R : F.Correlation) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Oblique_Shock_Max_Deflection (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value],
           [Gamma.Std_Dev, Mach.Std_Dev],
           [1.0, 1.0],
           "gamma,mach",
           R);
   end Oblique_Shock_Max_Deflection;

   function Oblique_Shock_Max_Deflection
     (Gamma, Mach : F.Measured) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Oblique_Shock_Max_Deflection (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value],
           [Gamma.Std_Dev, Mach.Std_Dev],
           [1.0, 1.0],
           "gamma,mach",
           No_R);
   end Oblique_Shock_Max_Deflection;

   function Oblique_Shock_Max_Deflection_Wave_Angle
     (Gamma, Mach : F.Measured; R : F.Correlation) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Oblique_Shock_Max_Deflection_Wave_Angle (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value],
           [Gamma.Std_Dev, Mach.Std_Dev],
           [1.0, 1.0],
           "gamma,mach",
           R);
   end Oblique_Shock_Max_Deflection_Wave_Angle;

   function Oblique_Shock_Max_Deflection_Wave_Angle
     (Gamma, Mach : F.Measured) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Oblique_Shock_Max_Deflection_Wave_Angle (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value],
           [Gamma.Std_Dev, Mach.Std_Dev],
           [1.0, 1.0],
           "gamma,mach",
           No_R);
   end Oblique_Shock_Max_Deflection_Wave_Angle;

   function Oblique_Shock_Sonic_Deflection
     (Gamma, Mach : F.Measured; R : F.Correlation) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Oblique_Shock_Sonic_Deflection (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value],
           [Gamma.Std_Dev, Mach.Std_Dev],
           [1.0, 1.0],
           "gamma,mach",
           R);
   end Oblique_Shock_Sonic_Deflection;

   function Oblique_Shock_Sonic_Deflection
     (Gamma, Mach : F.Measured) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Oblique_Shock_Sonic_Deflection (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value],
           [Gamma.Std_Dev, Mach.Std_Dev],
           [1.0, 1.0],
           "gamma,mach",
           No_R);
   end Oblique_Shock_Sonic_Deflection;

   function Oblique_Shock_Sonic_Wave_Angle
     (Gamma, Mach : F.Measured; R : F.Correlation) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Oblique_Shock_Sonic_Wave_Angle (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value],
           [Gamma.Std_Dev, Mach.Std_Dev],
           [1.0, 1.0],
           "gamma,mach",
           R);
   end Oblique_Shock_Sonic_Wave_Angle;

   function Oblique_Shock_Sonic_Wave_Angle
     (Gamma, Mach : F.Measured) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Oblique_Shock_Sonic_Wave_Angle (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value],
           [Gamma.Std_Dev, Mach.Std_Dev],
           [1.0, 1.0],
           "gamma,mach",
           No_R);
   end Oblique_Shock_Sonic_Wave_Angle;

end Ricemath_Oblique;
