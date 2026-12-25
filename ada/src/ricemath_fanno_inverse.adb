--  Copyright (c) 2026 Kevin J. Rice
with Ricemath_Fanno;

with Ricemath_Uncertainty;

package body Ricemath_Fanno_Inverse is
   package U is new Ricemath_Uncertainty (Real, F);
   package U is new Ricemath_Uncertainty (Real, F);
   package S is new Ricemath_Fanno (Real, F);
   function Fanno_Mach_From_Friction_Parameter
     (Gamma, Value : Real; Branch : Regime) return F.Result
   is (S.Compute (Gamma, Value, S.Friction, Branch));
   function Fanno_Mach_From_Total_Pressure_Ratio
     (Gamma, Ratio : Real; Branch : Regime) return F.Result
   is (S.Compute (Gamma, Ratio, S.P0, Branch));
   function Fanno_Mach_From_Temperature_Ratio
     (Gamma, Ratio : Real) return F.Result
   is (S.Compute (Gamma, Ratio, S.Temp));
   function Fanno_Mach_From_Pressure_Ratio
     (Gamma, Ratio : Real) return F.Result
   is (S.Compute (Gamma, Ratio, S.Press));

   No_R : constant F.Correlation (1 .. 0, 1 .. 0) :=
     [others => [others => F.Zero]];

   function Fanno_Mach_From_Friction_Parameter
     (Gamma, Value : F.Measured;
      Branch : Regime;
      R : F.Correlation) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Fanno_Mach_From_Friction_Parameter (V (1), V (2), Branch));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Value.Value],
           [Gamma.Std_Dev, Value.Std_Dev],
           [1.0, 0.0],
           "gamma,value",
           R);
   end Fanno_Mach_From_Friction_Parameter;

   function Fanno_Mach_From_Friction_Parameter
     (Gamma, Value : F.Measured; Branch : Regime) return F.Measured_Result
   is (Fanno_Mach_From_Friction_Parameter (Gamma, Value, Branch, No_R));

   function Fanno_Mach_From_Total_Pressure_Ratio
     (Gamma, Ratio : F.Measured;
      Branch : Regime;
      R : F.Correlation) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Fanno_Mach_From_Total_Pressure_Ratio (V (1), V (2), Branch));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Ratio.Value],
           [Gamma.Std_Dev, Ratio.Std_Dev],
           [1.0, 1.0],
           "gamma,ratio",
           R);
   end Fanno_Mach_From_Total_Pressure_Ratio;

   function Fanno_Mach_From_Total_Pressure_Ratio
     (Gamma, Ratio : F.Measured; Branch : Regime) return F.Measured_Result
   is (Fanno_Mach_From_Total_Pressure_Ratio (Gamma, Ratio, Branch, No_R));

   function Fanno_Mach_From_Temperature_Ratio
     (Gamma, Ratio : F.Measured; R : F.Correlation) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Fanno_Mach_From_Temperature_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Ratio.Value],
           [Gamma.Std_Dev, Ratio.Std_Dev],
           [1.0, 0.0],
           "gamma,ratio",
           R);
   end Fanno_Mach_From_Temperature_Ratio;

   function Fanno_Mach_From_Temperature_Ratio
     (Gamma, Ratio : F.Measured) return F.Measured_Result
   is (Fanno_Mach_From_Temperature_Ratio (Gamma, Ratio, No_R));

   function Fanno_Mach_From_Pressure_Ratio
     (Gamma, Ratio : F.Measured; R : F.Correlation) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Fanno_Mach_From_Pressure_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Ratio.Value],
           [Gamma.Std_Dev, Ratio.Std_Dev],
           [1.0, 0.0],
           "gamma,ratio",
           R);
   end Fanno_Mach_From_Pressure_Ratio;

   function Fanno_Mach_From_Pressure_Ratio
     (Gamma, Ratio : F.Measured) return F.Measured_Result
   is (Fanno_Mach_From_Pressure_Ratio (Gamma, Ratio, No_R));

   No_R : constant F.Correlation (1 .. 0, 1 .. 0) :=
     [others => [others => F.Zero]];

   function Fanno_Mach_From_Friction_Parameter
     (Gamma, Value : F.Measured; Branch : Regime;
      R : F.Correlation) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Fanno_Mach_From_Friction_Parameter (V (1), V (2), Branch));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Value.Value],
           [Gamma.Std_Dev, Value.Std_Dev],
           [1.0, 0.0],
           "gamma,value",
           R);
   end Fanno_Mach_From_Friction_Parameter;

   function Fanno_Mach_From_Friction_Parameter
     (Gamma, Value : F.Measured; Branch : Regime) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Fanno_Mach_From_Friction_Parameter (V (1), V (2), Branch));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Value.Value],
           [Gamma.Std_Dev, Value.Std_Dev],
           [1.0, 0.0],
           "gamma,value",
           No_R);
   end Fanno_Mach_From_Friction_Parameter;

   function Fanno_Mach_From_Total_Pressure_Ratio
     (Gamma, Ratio : F.Measured; Branch : Regime;
      R : F.Correlation) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Fanno_Mach_From_Total_Pressure_Ratio (V (1), V (2), Branch));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Ratio.Value],
           [Gamma.Std_Dev, Ratio.Std_Dev],
           [1.0, 1.0],
           "gamma,ratio",
           R);
   end Fanno_Mach_From_Total_Pressure_Ratio;

   function Fanno_Mach_From_Total_Pressure_Ratio
     (Gamma, Ratio : F.Measured; Branch : Regime) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Fanno_Mach_From_Total_Pressure_Ratio (V (1), V (2), Branch));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Ratio.Value],
           [Gamma.Std_Dev, Ratio.Std_Dev],
           [1.0, 1.0],
           "gamma,ratio",
           No_R);
   end Fanno_Mach_From_Total_Pressure_Ratio;

   function Fanno_Mach_From_Temperature_Ratio
     (Gamma, Ratio : F.Measured; R : F.Correlation) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Fanno_Mach_From_Temperature_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Ratio.Value],
           [Gamma.Std_Dev, Ratio.Std_Dev],
           [1.0, 0.0],
           "gamma,ratio",
           R);
   end Fanno_Mach_From_Temperature_Ratio;

   function Fanno_Mach_From_Temperature_Ratio
     (Gamma, Ratio : F.Measured) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Fanno_Mach_From_Temperature_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Ratio.Value],
           [Gamma.Std_Dev, Ratio.Std_Dev],
           [1.0, 0.0],
           "gamma,ratio",
           No_R);
   end Fanno_Mach_From_Temperature_Ratio;

   function Fanno_Mach_From_Pressure_Ratio
     (Gamma, Ratio : F.Measured; R : F.Correlation) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Fanno_Mach_From_Pressure_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Ratio.Value],
           [Gamma.Std_Dev, Ratio.Std_Dev],
           [1.0, 0.0],
           "gamma,ratio",
           R);
   end Fanno_Mach_From_Pressure_Ratio;

   function Fanno_Mach_From_Pressure_Ratio
     (Gamma, Ratio : F.Measured) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Fanno_Mach_From_Pressure_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Ratio.Value],
           [Gamma.Std_Dev, Ratio.Std_Dev],
           [1.0, 0.0],
           "gamma,ratio",
           No_R);
   end Fanno_Mach_From_Pressure_Ratio;
end Ricemath_Fanno_Inverse;
