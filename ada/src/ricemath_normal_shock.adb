--  Copyright (c) 2026 Kevin J. Rice

with Ricemath_Fanno;

with Ricemath_Uncertainty;

package body Ricemath_Normal_Shock is
   package U is new Ricemath_Uncertainty (Real, F);
   package Shared is new Ricemath_Fanno (Real, F);
   function Failure (Name, Reason : String) return F.Result
   renames Shared.Invalid;
   function Compute (G, M : Real; Op : Positive) return F.Result;
   function Compute (G, M : Real; Op : Positive) return F.Result is
      D, C, R, W, A, B, Q, Y : Real;
      Large_64               : constant Long_Float := 1.0E6;
      Small_64               : constant Long_Float := 0.01;
      Four_64                : constant Long_Float := 4.0;
   begin
      if not F.Is_Finite (G) or else G <= 1.0 then
         return Failure ("gamma", "must be finite and greater than 1");
      elsif not F.Is_Finite (M) or else M < 1.0 then
         return Failure ("mach", "must be finite and at least 1");
      end if;
      D := G - 1.0;
      C := G + 1.0;
      R := 1.0 / (M * M);
      if Op = 1 then
         Y := F.Sqrt ((2.0 * R + D) / (2.0 * G - D * R));
      elsif Op = 2 then
         W := (M - 1.0) * (M + 1.0);
         Y := 1.0 + 2.0 * G / (G + 1.0) * W;
      elsif Op = 3 then
         Y := C / (D + 2.0 * R);
      elsif Op = 4 then
         A := 2.0 * G * M - D / M;
         B := (D + 2.0 * R) / (C * C);
         Y := (A * B) * M;
      elsif Op = 5 then
         W := (M - 1.0) * (M + 1.0);
         A :=
           (if M < Real (Large_64)
            then 2.0 * W / (2.0 + D * M * M)
            else 2.0 * (1.0 - R) / (2.0 * R + D));
         if D < Real (Small_64) and M < Real (Large_64) then
            Q := 2.0 * W * (G + R) / (C * C);
            Y := F.Exp (F.Ln_1p (A) - F.Ln_1p (D * Q) / D);
         else
            B := 2.0 * G * W / (G + 1.0);
            Y := F.Exp (G / D * F.Ln_1p (A) - F.Ln_1p (B) / D);
         end if;

      else
         Q := (D + 2.0 * R) / (Real (Four_64) * G - 2.0 * D * R);
         B := (2.0 * G * M * M - D) / (G + 1.0);
         Y := F.Exp (G / D * F.Ln_1p (D * Q)) * B;
      end if;
      return Shared.Value (Y);
   end Compute;
   function Normal_Shock_Mach (Gamma, Mach : Real) return F.Result
   is (Compute (Gamma, Mach, 1));
   function Normal_Shock_Pressure_Ratio (Gamma, Mach : Real) return F.Result
   is (Compute (Gamma, Mach, 2));
   function Normal_Shock_Density_Ratio (Gamma, Mach : Real) return F.Result
   is (Compute (Gamma, Mach, 3));
   function Normal_Shock_Temperature_Ratio (Gamma, Mach : Real) return F.Result
   is (Compute (Gamma, Mach, 4));
   function Normal_Shock_Total_Pressure_Ratio
     (Gamma, Mach : Real) return F.Result
   is (Compute (Gamma, Mach, 5));
   function Normal_Shock_Pitot_Ratio (Gamma, Mach : Real) return F.Result
   is (Compute (Gamma, Mach, 6));

   No_R : constant F.Correlation (1 .. 0, 1 .. 0) :=
     [others => [others => F.Zero]];

   function Normal_Shock_Density_Ratio
     (Gamma, Mach : F.Measured; R : F.Correlation) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Normal_Shock_Density_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value],
           [Gamma.Std_Dev, Mach.Std_Dev],
           [1.0, 1.0],
           "gamma,mach",
           R);
   end Normal_Shock_Density_Ratio;

   function Normal_Shock_Density_Ratio
     (Gamma, Mach : F.Measured) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Normal_Shock_Density_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value],
           [Gamma.Std_Dev, Mach.Std_Dev],
           [1.0, 1.0],
           "gamma,mach",
           No_R);
   end Normal_Shock_Density_Ratio;

   function Normal_Shock_Mach
     (Gamma, Mach : F.Measured; R : F.Correlation) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Normal_Shock_Mach (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value],
           [Gamma.Std_Dev, Mach.Std_Dev],
           [1.0, 1.0],
           "gamma,mach",
           R);
   end Normal_Shock_Mach;

   function Normal_Shock_Mach
     (Gamma, Mach : F.Measured) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Normal_Shock_Mach (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value],
           [Gamma.Std_Dev, Mach.Std_Dev],
           [1.0, 1.0],
           "gamma,mach",
           No_R);
   end Normal_Shock_Mach;
   function Normal_Shock_Pitot_Ratio
     (Gamma, Mach : F.Measured; R : F.Correlation) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Normal_Shock_Pitot_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value],
           [Gamma.Std_Dev, Mach.Std_Dev],
           [1.0, 1.0],
           "gamma,mach",
           R);
   end Normal_Shock_Pitot_Ratio;

   function Normal_Shock_Pitot_Ratio
     (Gamma, Mach : F.Measured) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Normal_Shock_Pitot_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value],
           [Gamma.Std_Dev, Mach.Std_Dev],
           [1.0, 1.0],
           "gamma,mach",
           No_R);
   end Normal_Shock_Pitot_Ratio;

   function Normal_Shock_Pressure_Ratio
     (Gamma, Mach : F.Measured; R : F.Correlation) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Normal_Shock_Pressure_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value],
           [Gamma.Std_Dev, Mach.Std_Dev],
           [1.0, 1.0],
           "gamma,mach",
           R);
   end Normal_Shock_Pressure_Ratio;

   function Normal_Shock_Pressure_Ratio
     (Gamma, Mach : F.Measured) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Normal_Shock_Pressure_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value],
           [Gamma.Std_Dev, Mach.Std_Dev],
           [1.0, 1.0],
           "gamma,mach",
           No_R);
   end Normal_Shock_Pressure_Ratio;

   function Normal_Shock_Temperature_Ratio
     (Gamma, Mach : F.Measured; R : F.Correlation) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Normal_Shock_Temperature_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value],
           [Gamma.Std_Dev, Mach.Std_Dev],
           [1.0, 1.0],
           "gamma,mach",
           R);
   end Normal_Shock_Temperature_Ratio;

   function Normal_Shock_Temperature_Ratio
     (Gamma, Mach : F.Measured) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Normal_Shock_Temperature_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value],
           [Gamma.Std_Dev, Mach.Std_Dev],
           [1.0, 1.0],
           "gamma,mach",
           No_R);
   end Normal_Shock_Temperature_Ratio;

   function Normal_Shock_Total_Pressure_Ratio
     (Gamma, Mach : F.Measured; R : F.Correlation) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Normal_Shock_Total_Pressure_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value],
           [Gamma.Std_Dev, Mach.Std_Dev],
           [1.0, 1.0],
           "gamma,mach",
           R);
   end Normal_Shock_Total_Pressure_Ratio;

   function Normal_Shock_Total_Pressure_Ratio
     (Gamma, Mach : F.Measured) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Normal_Shock_Total_Pressure_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value],
           [Gamma.Std_Dev, Mach.Std_Dev],
           [1.0, 1.0],
           "gamma,mach",
           No_R);
   end Normal_Shock_Total_Pressure_Ratio;

end Ricemath_Normal_Shock;
