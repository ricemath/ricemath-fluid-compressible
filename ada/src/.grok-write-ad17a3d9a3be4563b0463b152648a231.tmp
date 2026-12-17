--  Copyright (c) 2026 Kevin J. Rice
with Ricemath_Fanno;
with Ricemath_Normal_Shock;
with Ricemath_Oblique;

package body Ricemath_Shock_Polar is
   package Shared is new Ricemath_Fanno (Real, F);
   package Shock is new Ricemath_Normal_Shock (Real, F);
   package Oblique is new Ricemath_Oblique (Real, F);
   function Missing (Reason : String) return Pair_Result
   is (False,
       No_Value,
       0,
       Reason'Length,
       (No_Value, 0, Reason'Length, Reason));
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
      Normal  : F.Result;
      S, C, Loss : Real;
   begin
      if not Checked.Ok then
         return Failed (Checked);
      end if;
      S := F.Sin (Beta);
      C := F.Cos (Beta);
      Normal :=
        Shock.Normal_Shock_Density_Ratio
          (Gamma, F.Maximum (Mach * S, 1.0));
      if not Normal.Ok then
         return Failed (Normal);
      end if;
      Loss := 1.0 - 1.0 / Normal.Value;
      return Done (1.0 - Loss * S * S, Loss * S * C);
   end Shock_Polar_Velocity;
   function Shock_Polar_Pressure (Gamma, Mach, Beta : Real) return Pair_Result
   is
      Theta  : constant F.Result :=
        Oblique.Oblique_Shock_Deflection (Gamma, Mach, Beta);
      Normal : F.Result;
   begin
      if not Theta.Ok then
         return Failed (Theta);
      end if;
      Normal :=
        Shock.Normal_Shock_Pressure_Ratio
          (Gamma, F.Maximum (Mach * F.Sin (Beta), 1.0));
      if not Normal.Ok then
         return Failed (Normal);
      end if;
      return Done (Theta.Value, Normal.Value);
   end Shock_Polar_Pressure;
end Ricemath_Shock_Polar;
