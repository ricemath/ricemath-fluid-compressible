--  Copyright (c) 2026 Kevin J. Rice
with Ricemath_Fanno;

with Ricemath_Uncertainty;

package body Ricemath_Isentropic_Inverse is
   package U is new Ricemath_Uncertainty (Real, F);
   package U is new Ricemath_Uncertainty (Real, F);
   package S is new Ricemath_Fanno (Real, F);
   function Isentropic_Mach_From_Temperature_Ratio
     (Gamma, Ratio : Real) return F.Result
   is (S.Compute (Gamma, Ratio, S.Total_T));
   function Isentropic_Mach_From_Pressure_Ratio
     (Gamma, Ratio : Real) return F.Result
   is (S.Compute (Gamma, Ratio, S.Total_P));
   function Isentropic_Mach_From_Density_Ratio
     (Gamma, Ratio : Real) return F.Result
   is (S.Compute (Gamma, Ratio, S.Total_Rho));
   function Isentropic_Mach_From_Area_Ratio
     (Gamma, Ratio : Real; Branch : Regime) return F.Result
   is (S.Compute (Gamma, Ratio, S.Area, Branch));

   No_R : constant F.Correlation (1 .. 0, 1 .. 0) :=
     [others => [others => F.Zero]];

   function Isentropic_Mach_From_Temperature_Ratio
     (Gamma, Ratio : F.Measured; R : F.Correlation) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Isentropic_Mach_From_Temperature_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Ratio.Value],
           [Gamma.Std_Dev, Ratio.Std_Dev],
           [1.0, 1.0],
           "gamma,ratio",
           R);
   end Isentropic_Mach_From_Temperature_Ratio;

   function Isentropic_Mach_From_Temperature_Ratio
     (Gamma, Ratio : F.Measured) return F.Measured_Result
   is (Isentropic_Mach_From_Temperature_Ratio (Gamma, Ratio, No_R));

   function Isentropic_Mach_From_Pressure_Ratio
     (Gamma, Ratio : F.Measured; R : F.Correlation) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Isentropic_Mach_From_Pressure_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Ratio.Value],
           [Gamma.Std_Dev, Ratio.Std_Dev],
           [1.0, 1.0],
           "gamma,ratio",
           R);
   end Isentropic_Mach_From_Pressure_Ratio;

   function Isentropic_Mach_From_Pressure_Ratio
     (Gamma, Ratio : F.Measured) return F.Measured_Result
   is (Isentropic_Mach_From_Pressure_Ratio (Gamma, Ratio, No_R));

   function Isentropic_Mach_From_Density_Ratio
     (Gamma, Ratio : F.Measured; R : F.Correlation) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Isentropic_Mach_From_Density_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Ratio.Value],
           [Gamma.Std_Dev, Ratio.Std_Dev],
           [1.0, 1.0],
           "gamma,ratio",
           R);
   end Isentropic_Mach_From_Density_Ratio;

   function Isentropic_Mach_From_Density_Ratio
     (Gamma, Ratio : F.Measured) return F.Measured_Result
   is (Isentropic_Mach_From_Density_Ratio (Gamma, Ratio, No_R));

   function Isentropic_Mach_From_Area_Ratio
     (Gamma, Ratio : F.Measured;
      Branch : Regime;
      R : F.Correlation) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Isentropic_Mach_From_Area_Ratio (V (1), V (2), Branch));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Ratio.Value],
           [Gamma.Std_Dev, Ratio.Std_Dev],
           [1.0, 1.0],
           "gamma,ratio",
           R);
   end Isentropic_Mach_From_Area_Ratio;

   function Isentropic_Mach_From_Area_Ratio
     (Gamma, Ratio : F.Measured; Branch : Regime) return F.Measured_Result
   is (Isentropic_Mach_From_Area_Ratio (Gamma, Ratio, Branch, No_R));

   No_R : constant F.Correlation (1 .. 0, 1 .. 0) :=
     [others => [others => F.Zero]];

   function Isentropic_Mach_From_Temperature_Ratio
     (Gamma, Ratio : F.Measured; R : F.Correlation) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Isentropic_Mach_From_Temperature_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Ratio.Value],
           [Gamma.Std_Dev, Ratio.Std_Dev],
           [1.0, 1.0],
           "gamma,ratio",
           R);
   end Isentropic_Mach_From_Temperature_Ratio;

   function Isentropic_Mach_From_Temperature_Ratio
     (Gamma, Ratio : F.Measured) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Isentropic_Mach_From_Temperature_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Ratio.Value],
           [Gamma.Std_Dev, Ratio.Std_Dev],
           [1.0, 1.0],
           "gamma,ratio",
           No_R);
   end Isentropic_Mach_From_Temperature_Ratio;

   function Isentropic_Mach_From_Pressure_Ratio
     (Gamma, Ratio : F.Measured; R : F.Correlation) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Isentropic_Mach_From_Pressure_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Ratio.Value],
           [Gamma.Std_Dev, Ratio.Std_Dev],
           [1.0, 1.0],
           "gamma,ratio",
           R);
   end Isentropic_Mach_From_Pressure_Ratio;

   function Isentropic_Mach_From_Pressure_Ratio
     (Gamma, Ratio : F.Measured) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Isentropic_Mach_From_Pressure_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Ratio.Value],
           [Gamma.Std_Dev, Ratio.Std_Dev],
           [1.0, 1.0],
           "gamma,ratio",
           No_R);
   end Isentropic_Mach_From_Pressure_Ratio;

   function Isentropic_Mach_From_Density_Ratio
     (Gamma, Ratio : F.Measured; R : F.Correlation) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Isentropic_Mach_From_Density_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Ratio.Value],
           [Gamma.Std_Dev, Ratio.Std_Dev],
           [1.0, 1.0],
           "gamma,ratio",
           R);
   end Isentropic_Mach_From_Density_Ratio;

   function Isentropic_Mach_From_Density_Ratio
     (Gamma, Ratio : F.Measured) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Isentropic_Mach_From_Density_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Ratio.Value],
           [Gamma.Std_Dev, Ratio.Std_Dev],
           [1.0, 1.0],
           "gamma,ratio",
           No_R);
   end Isentropic_Mach_From_Density_Ratio;

   function Isentropic_Mach_From_Area_Ratio
     (Gamma, Ratio : F.Measured; Branch : Regime;
      R : F.Correlation) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Isentropic_Mach_From_Area_Ratio (V (1), V (2), Branch));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Ratio.Value],
           [Gamma.Std_Dev, Ratio.Std_Dev],
           [1.0, 1.0],
           "gamma,ratio",
           R);
   end Isentropic_Mach_From_Area_Ratio;

   function Isentropic_Mach_From_Area_Ratio
     (Gamma, Ratio : F.Measured; Branch : Regime) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Isentropic_Mach_From_Area_Ratio (V (1), V (2), Branch));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Ratio.Value],
           [Gamma.Std_Dev, Ratio.Std_Dev],
           [1.0, 1.0],
           "gamma,ratio",
           No_R);
   end Isentropic_Mach_From_Area_Ratio;
end Ricemath_Isentropic_Inverse;
