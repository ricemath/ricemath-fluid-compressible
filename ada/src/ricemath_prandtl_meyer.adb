--  Copyright (c) 2026 Kevin J. Rice
with Ricemath_Fanno;

with Ricemath_Uncertainty;

package body Ricemath_Prandtl_Meyer is
   package U is new Ricemath_Uncertainty (Real, F);
   package S is new Ricemath_Fanno (Real, F);
   function Check (G, X : Real; Name : String; Lower : Real) return F.Result;
   function Check (G, X : Real; Name : String; Lower : Real) return F.Result
   is (if not F.Is_Finite (G) or else G <= 1.0
       then S.Invalid ("gamma", "must be finite and greater than 1")
       elsif not F.Is_Finite (X) or else X < Lower
       then
         S.Invalid
           (Name,
            (if Lower = 1.0
             then "must be finite and at least 1"
             else "must be finite and at least 0"))
       else S.Value (0.0));
   function Prandtl_Meyer_Angle (Gamma, Mach : Real) return F.Result is
      Checked                                                     :
        constant F.Result := Check (Gamma, Mach, "mach", 1.0);
      K, X, Inv_K, K_Power, X_Squared, X_Power, Sum, Term, Root_K : Real;
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      K := (Gamma + 1.0) / (Gamma - 1.0);
      X := F.Sqrt ((Mach - 1.0) * (Mach + 1.0));
      if X <= 0.5 then
         Inv_K := 1.0 / K;
         K_Power := Inv_K;
         X_Squared := X * X;
         X_Power := X_Squared * X;
         Sum := 0.0;
         for N in 0 .. 79 loop
            Term :=
              (1.0 - K_Power) * X_Power / F.From_F64 (Long_Float (2 * N + 3));
            Sum := Sum + Term;
            exit when abs Term <= F.Epsilon * abs Sum;
            K_Power := K_Power * Inv_K;
            X_Power := -X_Power * X_Squared;
         end loop;
         return S.Value (Sum);
      end if;
      Root_K := F.Sqrt (K);
      return S.Value (Root_K * F.Atan (X / Root_K) - F.Atan (X));
   end Prandtl_Meyer_Angle;
   function Prandtl_Meyer_Max_Angle (Gamma : Real) return F.Result is
      Checked : constant F.Result := Check (Gamma, 0.0, "", 0.0);
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      return
        S.Value (F.Frac_Pi_2 * (F.Sqrt ((Gamma + 1.0) / (Gamma - 1.0)) - 1.0));
   end Prandtl_Meyer_Max_Angle;
   function Prandtl_Meyer_Mach (Gamma, Nu : Real) return F.Result is
      Checked : constant F.Result := Check (Gamma, Nu, "nu", 0.0);
      function Evaluate (Mach : Real) return Real;
      function Evaluate (Mach : Real) return Real is
         Y : constant F.Result := Prandtl_Meyer_Angle (Gamma, Mach);
      begin
         return (if Y.Ok then Y.Value else F.NaN);
      end Evaluate;
      function Find is new S.Solve (Evaluate);
      Reason  : constant String :=
        "the angle is at or above the Prandtl-Meyer maximum";
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      declare
         Limit : constant F.Result := Prandtl_Meyer_Max_Angle (Gamma);
      begin
         if not Limit.Ok then
            return Limit;
         elsif Nu >= Limit.Value then
            return
              (False,
               No_Value,
               0,
               Reason'Length,
               (No_Value, 0, Reason'Length, Reason));
         end if;
      end;
      return (if Nu = 0.0 then S.Value (1.0) else Find (Nu, Supersonic));
   end Prandtl_Meyer_Mach;
   function Expansion_Fan_Mach (Gamma, Mach, Turn : Real) return F.Result is
      Checked : constant F.Result := Check (Gamma, Mach, "mach", 1.0);
   begin
      if not Checked.Ok then
         return Checked;
      elsif not F.Is_Finite (Turn) or else Turn < 0.0 then
         return S.Invalid ("turn", "must be finite and at least 0");
      end if;
      declare
         Nu : constant F.Result := Prandtl_Meyer_Angle (Gamma, Mach);
      begin
         return
           (if Nu.Ok then Prandtl_Meyer_Mach (Gamma, Nu.Value + Turn) else Nu);
      end;
   end Expansion_Fan_Mach;
   function Mach_Angle (Mach : Real) return F.Result is
      Checked : constant F.Result := Check (2.0, Mach, "mach", 1.0);
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      return
        S.Value
          ((if Mach <= 2.0
            then F.Atan2 (1.0, F.Sqrt ((Mach - 1.0) * (Mach + 1.0)))
            else F.Asin (1.0 / Mach)));
   end Mach_Angle;

   No_R : constant F.Correlation (1 .. 0, 1 .. 0) :=
     [others => [others => F.Zero]];

   function Expansion_Fan_Mach
     (Gamma, Mach, Turn : F.Measured; R : F.Correlation)
      return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Expansion_Fan_Mach (V (1), V (2), V (3)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value, Turn.Value],
           [Gamma.Std_Dev, Mach.Std_Dev, Turn.Std_Dev],
           [1.0, 1.0, 0.0],
           "gamma,mach,turn",
           R);
   end Expansion_Fan_Mach;

   function Expansion_Fan_Mach
     (Gamma, Mach, Turn : F.Measured) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Expansion_Fan_Mach (V (1), V (2), V (3)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value, Turn.Value],
           [Gamma.Std_Dev, Mach.Std_Dev, Turn.Std_Dev],
           [1.0, 1.0, 0.0],
           "gamma,mach,turn",
           No_R);
   end Expansion_Fan_Mach;

   function Mach_Angle
     (Mach : F.Measured; R : F.Correlation) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Mach_Angle (V (1)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return Run ([Mach.Value], [Mach.Std_Dev], [1.0], "mach", R);
   end Mach_Angle;

   function Mach_Angle (Mach : F.Measured) return F.Measured_Result is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Mach_Angle (V (1)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return Run ([Mach.Value], [Mach.Std_Dev], [1.0], "mach", No_R);
   end Mach_Angle;
   function Prandtl_Meyer_Angle
     (Gamma, Mach : F.Measured; R : F.Correlation) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Prandtl_Meyer_Angle (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value],
           [Gamma.Std_Dev, Mach.Std_Dev],
           [1.0, 1.0],
           "gamma,mach",
           R);
   end Prandtl_Meyer_Angle;

   function Prandtl_Meyer_Angle
     (Gamma, Mach : F.Measured) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Prandtl_Meyer_Angle (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value],
           [Gamma.Std_Dev, Mach.Std_Dev],
           [1.0, 1.0],
           "gamma,mach",
           No_R);
   end Prandtl_Meyer_Angle;

   function Prandtl_Meyer_Max_Angle
     (Gamma : F.Measured; R : F.Correlation) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Prandtl_Meyer_Max_Angle (V (1)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value],
           [Gamma.Std_Dev],
           [1.0],
           "gamma",
           R);
   end Prandtl_Meyer_Max_Angle;

   function Prandtl_Meyer_Max_Angle
     (Gamma : F.Measured) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Prandtl_Meyer_Max_Angle (V (1)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value],
           [Gamma.Std_Dev],
           [1.0],
           "gamma",
           No_R);
   end Prandtl_Meyer_Max_Angle;

   function Prandtl_Meyer_Mach
     (Gamma, Nu : F.Measured; R : F.Correlation) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Prandtl_Meyer_Mach (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Nu.Value],
           [Gamma.Std_Dev, Nu.Std_Dev],
           [1.0, 0.0],
           "gamma,nu",
           R);
   end Prandtl_Meyer_Mach;

   function Prandtl_Meyer_Mach
     (Gamma, Nu : F.Measured) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Prandtl_Meyer_Mach (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Nu.Value],
           [Gamma.Std_Dev, Nu.Std_Dev],
           [1.0, 0.0],
           "gamma,nu",
           No_R);
   end Prandtl_Meyer_Mach;

end Ricemath_Prandtl_Meyer;
