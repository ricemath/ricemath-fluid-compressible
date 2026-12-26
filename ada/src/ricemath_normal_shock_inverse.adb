--  Copyright (c) 2026 Kevin J. Rice
with Ricemath_Normal_Shock;
with Ricemath_Fanno;

with Ricemath_Uncertainty;

package body Ricemath_Normal_Shock_Inverse is
   package U is new Ricemath_Uncertainty (Real, F);
   package S is new Ricemath_Normal_Shock (Real, F);
   package Solver is new Ricemath_Fanno (Real, F);
   function Failure (Reason : String; Name : String := "") return F.Result
   is (if Name = ""
       then
         (False,
          No_Value,
          0,
          Reason'Length,
          (No_Value, 0, Reason'Length, Reason))
       else Solver.Invalid (Name, Reason));
   function Value (X : Real) return F.Result renames Solver.Value;
   function Total (G, R : Real) return F.Result;
   function Total (G, R : Real) return F.Result is
      function Evaluate (M : Real) return Real
      is (if S.Normal_Shock_Total_Pressure_Ratio (G, M).Ok
          then S.Normal_Shock_Total_Pressure_Ratio (G, M).Value
          else F.NaN);
      function Solve is new Solver.Solve (Evaluate);
   begin
      return Solve (R, Supersonic);
   end Total;
   procedure Screen
     (G, R : Real; Op : Positive; Done : out Boolean; Res : out F.Result);
   procedure Screen
     (G, R : Real; Op : Positive; Done : out Boolean; Res : out F.Result)
   is
      Name : constant String := (if Op = 4 then "mach2" else "ratio");
      D    : constant Real := G - 1.0;
   begin
      Done := True;
      Res := Value (1.0);
      if not F.Is_Finite (G) or else G <= 1.0 then
         Res := Failure ("must be finite and greater than 1", "gamma");
      elsif not F.Is_Finite (R) or else R < 0.0 then
         Res := Failure ("must be finite and at least 0", Name);
      elsif Op <= 3 and R < 1.0 then
         Res :=
           Failure
             ("a "
              & (case Op is
                   when 1      => "pressure",
                   when 2      => "density",
                   when others => "temperature")
              & " ratio below 1 is not a normal shock");
      elsif Op = 4 and then (R > 1.0 or else R * R <= D / (2.0 * G)) then
         Res :=
           Failure
             ("downstream Mach above 1 or at or below its lower limit "
              & "is not a normal shock");
      elsif Op = 5 and then (R = 0.0 or R > 1.0) then
         Res :=
           Failure
             ("a total pressure ratio of 0 or above 1 is not a normal shock");
      elsif R /= 1.0 then
         Done := False;
      end if;
   end Screen;
   function Density_Case (G, R : Real) return F.Result;
   function Density_Case (G, R : Real) return F.Result is
      D             : constant Real := G - 1.0;
      C             : constant Real := G + 1.0;
      Denom         : constant Real := C - D * R;
      Rm1           : constant Real := R - 1.0;
      Gap           : constant Real := 2.0 - D * Rm1;
      Density_Limit : constant String :=
        "a density ratio at or above (gamma + 1) / (gamma - 1) "
        & "is not a normal shock";
   begin
      if Denom <= C * F.Epsilon then
         if (R + 1.0) / Rm1 > G and Gap > 0.0 then
            return Value (F.Sqrt (2.0 * R / Gap));
         end if;
         return Failure (Density_Limit);
      end if;
      return Value (F.Sqrt (2.0 * R / Denom));
   end Density_Case;
   function Temperature_Case (G, R : Real) return F.Result;
   function Temperature_Case (G, R : Real) return F.Result is
      D    : constant Real := G - 1.0;
      C    : constant Real := G + 1.0;
      Nb   : constant Real := 2.0 * (D * D) + (R - 1.0) * (C * C);
      Disc : constant Real := Nb * Nb + 16.0 * G * (D * D);
   begin
      return Value (F.Sqrt ((Nb + F.Sqrt (Disc)) / (4.0 * G * D)));
   end Temperature_Case;
   function Compute (G, R : Real; Op : Positive) return F.Result;
   function Compute (G, R : Real; Op : Positive) return F.Result is
      D    : constant Real := G - 1.0;
      C    : constant Real := G + 1.0;
      Done : Boolean;
      Res  : F.Result := Value (1.0);
   begin
      Screen (G, R, Op, Done, Res);
      if Done then
         return Res;
      end if;
      if Op = 1 then
         return Value (F.Sqrt (1.0 + C / (2.0 * G) * (R - 1.0)));
      elsif Op = 2 then
         return Density_Case (G, R);
      elsif Op = 3 then
         return Temperature_Case (G, R);
      elsif Op = 4 then
         return Value (F.Sqrt ((2.0 + D * (R * R)) / (2.0 * G * (R * R) - D)));
      else
         return Total (G, R);
      end if;
   end Compute;
   function Normal_Shock_Mach_From_Pressure_Ratio
     (Gamma, Ratio : Real) return F.Result
   is (Compute (Gamma, Ratio, 1));
   function Normal_Shock_Mach_From_Density_Ratio
     (Gamma, Ratio : Real) return F.Result
   is (Compute (Gamma, Ratio, 2));
   function Normal_Shock_Mach_From_Temperature_Ratio
     (Gamma, Ratio : Real) return F.Result
   is (Compute (Gamma, Ratio, 3));
   function Normal_Shock_Mach_From_Downstream_Mach
     (Gamma, Mach2 : Real) return F.Result
   is (Compute (Gamma, Mach2, 4));
   function Normal_Shock_Mach_From_Total_Pressure_Ratio
     (Gamma, Ratio : Real) return F.Result
   is (Compute (Gamma, Ratio, 5));

   No_R : constant F.Correlation (1 .. 0, 1 .. 0) :=
     [others => [others => F.Zero]];

   function Normal_Shock_Mach_From_Pressure_Ratio
     (Gamma, Ratio : F.Measured; R : F.Correlation) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Normal_Shock_Mach_From_Pressure_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Ratio.Value],
           [Gamma.Std_Dev, Ratio.Std_Dev],
           [1.0, 1.0],
           "gamma,ratio",
           R);
   end Normal_Shock_Mach_From_Pressure_Ratio;

   function Normal_Shock_Mach_From_Pressure_Ratio
     (Gamma, Ratio : F.Measured) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Normal_Shock_Mach_From_Pressure_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Ratio.Value],
           [Gamma.Std_Dev, Ratio.Std_Dev],
           [1.0, 1.0],
           "gamma,ratio",
           No_R);
   end Normal_Shock_Mach_From_Pressure_Ratio;

   function Normal_Shock_Mach_From_Density_Ratio
     (Gamma, Ratio : F.Measured; R : F.Correlation) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Normal_Shock_Mach_From_Density_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Ratio.Value],
           [Gamma.Std_Dev, Ratio.Std_Dev],
           [1.0, 1.0],
           "gamma,ratio",
           R);
   end Normal_Shock_Mach_From_Density_Ratio;

   function Normal_Shock_Mach_From_Density_Ratio
     (Gamma, Ratio : F.Measured) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Normal_Shock_Mach_From_Density_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Ratio.Value],
           [Gamma.Std_Dev, Ratio.Std_Dev],
           [1.0, 1.0],
           "gamma,ratio",
           No_R);
   end Normal_Shock_Mach_From_Density_Ratio;

   function Normal_Shock_Mach_From_Temperature_Ratio
     (Gamma, Ratio : F.Measured; R : F.Correlation) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Normal_Shock_Mach_From_Temperature_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Ratio.Value],
           [Gamma.Std_Dev, Ratio.Std_Dev],
           [1.0, 1.0],
           "gamma,ratio",
           R);
   end Normal_Shock_Mach_From_Temperature_Ratio;

   function Normal_Shock_Mach_From_Temperature_Ratio
     (Gamma, Ratio : F.Measured) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Normal_Shock_Mach_From_Temperature_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Ratio.Value],
           [Gamma.Std_Dev, Ratio.Std_Dev],
           [1.0, 1.0],
           "gamma,ratio",
           No_R);
   end Normal_Shock_Mach_From_Temperature_Ratio;

   function Normal_Shock_Mach_From_Downstream_Mach
     (Gamma, Mach2 : F.Measured; R : F.Correlation) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Normal_Shock_Mach_From_Downstream_Mach (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach2.Value],
           [Gamma.Std_Dev, Mach2.Std_Dev],
           [1.0, 0.0],
           "gamma,mach2",
           R);
   end Normal_Shock_Mach_From_Downstream_Mach;

   function Normal_Shock_Mach_From_Downstream_Mach
     (Gamma, Mach2 : F.Measured) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Normal_Shock_Mach_From_Downstream_Mach (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach2.Value],
           [Gamma.Std_Dev, Mach2.Std_Dev],
           [1.0, 0.0],
           "gamma,mach2",
           No_R);
   end Normal_Shock_Mach_From_Downstream_Mach;

   function Normal_Shock_Mach_From_Total_Pressure_Ratio
     (Gamma, Ratio : F.Measured; R : F.Correlation) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Normal_Shock_Mach_From_Total_Pressure_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Ratio.Value],
           [Gamma.Std_Dev, Ratio.Std_Dev],
           [1.0, 0.0],
           "gamma,ratio",
           R);
   end Normal_Shock_Mach_From_Total_Pressure_Ratio;

   function Normal_Shock_Mach_From_Total_Pressure_Ratio
     (Gamma, Ratio : F.Measured) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Normal_Shock_Mach_From_Total_Pressure_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Ratio.Value],
           [Gamma.Std_Dev, Ratio.Std_Dev],
           [1.0, 0.0],
           "gamma,ratio",
           No_R);
   end Normal_Shock_Mach_From_Total_Pressure_Ratio;
end Ricemath_Normal_Shock_Inverse;
