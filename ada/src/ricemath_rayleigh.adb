--  Copyright (c) 2026 Kevin J. Rice
with Ricemath_Fanno;

with Ricemath_Uncertainty;

package body Ricemath_Rayleigh is
   package U is new Ricemath_Uncertainty (Real, F);
   package S is new Ricemath_Fanno (Real, F);
   function Inputs
     (Gamma, Mach : Real; Positive : Boolean := False) return F.Result
   is (if not F.Is_Finite (Gamma) or else Gamma <= F.One
       then S.Invalid ("gamma", "must be finite and greater than 1")
       elsif not F.Is_Finite (Mach)
         or else (if Positive then Mach <= F.Zero else Mach < F.Zero)
       then
         S.Invalid
           ("mach",
            (if Positive
             then "must be finite and greater than 0"
             else "must be finite and at least 0"))
       else (True, No_Value, 0, 0, F.Zero));
   function Rayleigh_Pressure_Ratio (Gamma, Mach : Real) return F.Result is
      Checked : constant F.Result := Inputs (Gamma, Mach);
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      return S.Value ((Gamma + F.One) / (F.One + Gamma * Mach * Mach));
   end Rayleigh_Pressure_Ratio;
   function Rayleigh_Temperature_Ratio (Gamma, Mach : Real) return F.Result is
      Checked : constant F.Result := Inputs (Gamma, Mach);
      T       : Real;
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      T := (Gamma + F.One) / (F.One / Mach + Gamma * Mach);
      return S.Value (T * T);
   end Rayleigh_Temperature_Ratio;
   function Rayleigh_Density_Ratio (Gamma, Mach : Real) return F.Result is
      Checked : constant F.Result := Inputs (Gamma, Mach, True);
      R       : Real;
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      R := F.One / (Mach * Mach);
      return S.Value ((R + Gamma) / (Gamma + F.One));
   end Rayleigh_Density_Ratio;
   function Rayleigh_Velocity_Ratio (Gamma, Mach : Real) return F.Result is
      Checked : constant F.Result := Inputs (Gamma, Mach);
      R       : Real;
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      R := F.One / (Mach * Mach);
      return S.Value ((Gamma + F.One) / (R + Gamma));
   end Rayleigh_Velocity_Ratio;
   function Rayleigh_Total_Temperature_Ratio
     (Gamma, Mach : Real) return F.Result
   is
      Checked    : constant F.Result := Inputs (Gamma, Mach);
      D, Q, R, H : Real;
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      if Mach <= F.One then
         D := F.One + Gamma * Mach * Mach;
         Q := (Gamma - F.One) * Mach * Mach * F.Half;
         return
           S.Value
             (F.Two * (Gamma + F.One) * Mach * Mach * (F.One + Q) / (D * D));
      end if;
      R := F.One / (Mach * Mach);
      H := (Gamma - F.One) * F.Half;
      return
        S.Value
          (F.Two * (Gamma + F.One) * (R + H) / ((R + Gamma) * (R + Gamma)));
   end Rayleigh_Total_Temperature_Ratio;
   function Rayleigh_Total_Pressure_Ratio (Gamma, Mach : Real) return F.Result
   is
      Checked : constant F.Result := Inputs (Gamma, Mach);
      W, P, X : Real;
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      W := (Mach - F.One) * (Mach + F.One);
      P := (Gamma + F.One) / (F.One + Gamma * Mach * Mach);
      X :=
        Gamma
        / (Gamma - F.One)
        * F.Ln_1p ((Gamma - F.One) * W / (Gamma + F.One));
      return S.Value (F.Exp (X + F.Ln (P)));
   end Rayleigh_Total_Pressure_Ratio;
   No_R : constant F.Correlation (1 .. 0, 1 .. 0) :=
     [others => [others => F.Zero]];

   function Rayleigh_Pressure_Ratio
     (Gamma, Mach : F.Measured; R : F.Correlation) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Rayleigh_Pressure_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value],
           [Gamma.Std_Dev, Mach.Std_Dev],
           [1.0, 0.0],
           "gamma,mach",
           R);
   end Rayleigh_Pressure_Ratio;

   function Rayleigh_Pressure_Ratio
     (Gamma, Mach : F.Measured) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Rayleigh_Pressure_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value],
           [Gamma.Std_Dev, Mach.Std_Dev],
           [1.0, 0.0],
           "gamma,mach",
           No_R);
   end Rayleigh_Pressure_Ratio;

   function Rayleigh_Temperature_Ratio
     (Gamma, Mach : F.Measured; R : F.Correlation) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Rayleigh_Temperature_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value],
           [Gamma.Std_Dev, Mach.Std_Dev],
           [1.0, 0.0],
           "gamma,mach",
           R);
   end Rayleigh_Temperature_Ratio;

   function Rayleigh_Temperature_Ratio
     (Gamma, Mach : F.Measured) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Rayleigh_Temperature_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value],
           [Gamma.Std_Dev, Mach.Std_Dev],
           [1.0, 0.0],
           "gamma,mach",
           No_R);
   end Rayleigh_Temperature_Ratio;

   function Rayleigh_Density_Ratio
     (Gamma, Mach : F.Measured; R : F.Correlation) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Rayleigh_Density_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value],
           [Gamma.Std_Dev, Mach.Std_Dev],
           [1.0, 0.0],
           "gamma,mach",
           R);
   end Rayleigh_Density_Ratio;

   function Rayleigh_Density_Ratio
     (Gamma, Mach : F.Measured) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Rayleigh_Density_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value],
           [Gamma.Std_Dev, Mach.Std_Dev],
           [1.0, 0.0],
           "gamma,mach",
           No_R);
   end Rayleigh_Density_Ratio;

   function Rayleigh_Velocity_Ratio
     (Gamma, Mach : F.Measured; R : F.Correlation) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Rayleigh_Velocity_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value],
           [Gamma.Std_Dev, Mach.Std_Dev],
           [1.0, 0.0],
           "gamma,mach",
           R);
   end Rayleigh_Velocity_Ratio;

   function Rayleigh_Velocity_Ratio
     (Gamma, Mach : F.Measured) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Rayleigh_Velocity_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value],
           [Gamma.Std_Dev, Mach.Std_Dev],
           [1.0, 0.0],
           "gamma,mach",
           No_R);
   end Rayleigh_Velocity_Ratio;

   function Rayleigh_Total_Temperature_Ratio
     (Gamma, Mach : F.Measured; R : F.Correlation) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Rayleigh_Total_Temperature_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value],
           [Gamma.Std_Dev, Mach.Std_Dev],
           [1.0, 0.0],
           "gamma,mach",
           R);
   end Rayleigh_Total_Temperature_Ratio;

   function Rayleigh_Total_Temperature_Ratio
     (Gamma, Mach : F.Measured) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Rayleigh_Total_Temperature_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value],
           [Gamma.Std_Dev, Mach.Std_Dev],
           [1.0, 0.0],
           "gamma,mach",
           No_R);
   end Rayleigh_Total_Temperature_Ratio;

   function Rayleigh_Total_Pressure_Ratio
     (Gamma, Mach : F.Measured; R : F.Correlation) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Rayleigh_Total_Pressure_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value],
           [Gamma.Std_Dev, Mach.Std_Dev],
           [1.0, 0.0],
           "gamma,mach",
           R);
   end Rayleigh_Total_Pressure_Ratio;

   function Rayleigh_Total_Pressure_Ratio
     (Gamma, Mach : F.Measured) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Rayleigh_Total_Pressure_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value],
           [Gamma.Std_Dev, Mach.Std_Dev],
           [1.0, 0.0],
           "gamma,mach",
           No_R);
   end Rayleigh_Total_Pressure_Ratio;

end Ricemath_Rayleigh;
