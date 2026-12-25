--  Copyright (c) 2026 Kevin J. Rice

with Ricemath_Normal_Shock;
with Ricemath_Oblique;

with Ricemath_Uncertainty;

package body Ricemath_Shock_Polar is
   package U is new Ricemath_Uncertainty (Real, F);
   package Shock is new Ricemath_Normal_Shock (Real, F);
   package Oblique is new Ricemath_Oblique (Real, F);
   function Missing (Reason : String) return Pair_Result
   is (False,
       No_Value,
       0,
       Reason'Length,
       (No_Value, 0, Reason'Length, Reason));
   function Failed (Item : F.Result) return Pair_Result;
   function Failed (Item : F.Result) return Pair_Result is
   begin
      if not Item.Ok then
         return
           (False,
            Item.Kind,
            Item.Name_Length,
            Item.Reason_Length,
            Item.Failure);
      end if;
      return Missing ("the result is not a finite value of the type");
   end Failed;
   function Done (First, Second : Real) return Pair_Result;
   function Done (First, Second : Real) return Pair_Result is
      Nonfinite : constant String :=
        "the result is not a finite value of the type";
   begin
      if not F.Is_Finite (First) then
         return Missing (Nonfinite);
      elsif not F.Is_Finite (Second) then
         return Missing (Nonfinite);
      end if;
      return (True, No_Value, 0, 0, (First, Second));
   end Done;
   function Shock_Polar_Velocity (Gamma, Mach, Beta : Real) return Pair_Result
   is
      Checked : constant F.Result :=
        Oblique.Oblique_Shock_Deflection (Gamma, Mach, Beta);
   begin
      if not Checked.Ok then
         return Failed (Checked);
      end if;
      declare
         S      : constant Real := F.Sin (Beta);
         C      : constant Real := F.Cos (Beta);
         Normal : constant F.Result :=
           Shock.Normal_Shock_Density_Ratio (Gamma, F.Maximum (Mach * S, 1.0));
      begin
         if not Normal.Ok then
            return Failed (Normal);
         end if;
         declare
            Loss : constant Real := 1.0 - 1.0 / Normal.Value;
         begin
            return Done (1.0 - Loss * S * S, Loss * S * C);
         end;
      end;
   end Shock_Polar_Velocity;
   function Shock_Polar_Pressure (Gamma, Mach, Beta : Real) return Pair_Result
   is
      Theta : constant F.Result :=
        Oblique.Oblique_Shock_Deflection (Gamma, Mach, Beta);
   begin
      if not Theta.Ok then
         return Failed (Theta);
      end if;
      declare
         Normal : constant F.Result :=
           Shock.Normal_Shock_Pressure_Ratio
             (Gamma, F.Maximum (Mach * F.Sin (Beta), 1.0));
      begin
         if not Normal.Ok then
            return Failed (Normal);
         end if;
         return Done (Theta.Value, Normal.Value);
      end;
   end Shock_Polar_Pressure;
   No_R : constant F.Correlation (1 .. 0, 1 .. 0) :=
     [others => [others => F.Zero]];

   function Shock_Polar_Velocity
     (Gamma, Mach, Beta : F.Measured) return F.Measured_Set_Result
   is
      function Plain_Call (V : F.Gradient; K : Positive) return F.Result;
      function Plain_Call (V : F.Gradient; K : Positive) return F.Result is
         P : constant Pair_Result :=
           Shock_Polar_Velocity (V (1), V (2), V (3));
      begin
         if not P.Ok then
            return (False, P.Kind, P.Name_Length, P.Reason_Length, P.Failure);
         end if;
         return
           (True,
            No_Value,
            0,
            0,
            (case K is
               when 1      => P.Value.First,
               when others => P.Value.Second));
      end Plain_Call;
      function Run is new U.Numeric_Set (2, Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value, Beta.Value],
           [Gamma.Std_Dev, Mach.Std_Dev, Beta.Std_Dev],
           [1.0, 1.0, 0.0],
           "gamma,mach,beta",
           No_R);
   end Shock_Polar_Velocity;

   function Shock_Polar_Velocity
     (Gamma, Mach, Beta : F.Measured; R : F.Correlation)
      return F.Measured_Set_Result
   is
      function Plain_Call (V : F.Gradient; K : Positive) return F.Result;
      function Plain_Call (V : F.Gradient; K : Positive) return F.Result is
         P : constant Pair_Result :=
           Shock_Polar_Velocity (V (1), V (2), V (3));
      begin
         if not P.Ok then
            return (False, P.Kind, P.Name_Length, P.Reason_Length, P.Failure);
         end if;
         return
           (True,
            No_Value,
            0,
            0,
            (case K is
               when 1      => P.Value.First,
               when others => P.Value.Second));
      end Plain_Call;
      function Run is new U.Numeric_Set (2, Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value, Beta.Value],
           [Gamma.Std_Dev, Mach.Std_Dev, Beta.Std_Dev],
           [1.0, 1.0, 0.0],
           "gamma,mach,beta",
           R);
   end Shock_Polar_Velocity;

   function Shock_Polar_Pressure
     (Gamma, Mach, Beta : F.Measured) return F.Measured_Set_Result
   is
      function Plain_Call (V : F.Gradient; K : Positive) return F.Result;
      function Plain_Call (V : F.Gradient; K : Positive) return F.Result is
         P : constant Pair_Result :=
           Shock_Polar_Pressure (V (1), V (2), V (3));
      begin
         if not P.Ok then
            return (False, P.Kind, P.Name_Length, P.Reason_Length, P.Failure);
         end if;
         return
           (True,
            No_Value,
            0,
            0,
            (case K is
               when 1      => P.Value.First,
               when others => P.Value.Second));
      end Plain_Call;
      function Run is new U.Numeric_Set (2, Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value, Beta.Value],
           [Gamma.Std_Dev, Mach.Std_Dev, Beta.Std_Dev],
           [1.0, 1.0, 0.0],
           "gamma,mach,beta",
           No_R);
   end Shock_Polar_Pressure;

   function Shock_Polar_Pressure
     (Gamma, Mach, Beta : F.Measured; R : F.Correlation)
      return F.Measured_Set_Result
   is
      function Plain_Call (V : F.Gradient; K : Positive) return F.Result;
      function Plain_Call (V : F.Gradient; K : Positive) return F.Result is
         P : constant Pair_Result :=
           Shock_Polar_Pressure (V (1), V (2), V (3));
      begin
         if not P.Ok then
            return (False, P.Kind, P.Name_Length, P.Reason_Length, P.Failure);
         end if;
         return
           (True,
            No_Value,
            0,
            0,
            (case K is
               when 1      => P.Value.First,
               when others => P.Value.Second));
      end Plain_Call;
      function Run is new U.Numeric_Set (2, Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Mach.Value, Beta.Value],
           [Gamma.Std_Dev, Mach.Std_Dev, Beta.Std_Dev],
           [1.0, 1.0, 0.0],
           "gamma,mach,beta",
           R);
   end Shock_Polar_Pressure;

end Ricemath_Shock_Polar;
