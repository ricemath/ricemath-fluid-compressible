--  Copyright (c) 2026 Kevin J. Rice
with Ricemath_Fluid_Compressible; use Ricemath_Fluid_Compressible;

generic
   type Real is digits <>;
   with package F is new Ricemath_Fluid_Compressible.Numerics (Real);
package Ricemath_Oblique_Wave with SPARK_Mode => Off is
   --  IEEE arithmetic and elementary functions are outside SPARK proof.
   --  Solve theta(beta)=theta on the selected branch; angles are radians.
   --  Gamma and Mach have no units. Invalid_Input: finite gamma > 1,
   --  then finite mach >= 1, then finite theta >= 0, in that order.
   --  No_Value: detached shock or nonfinite result.
   --  No_Convergence: solver step limit.
   function Oblique_Shock_Wave_Angle
     (Gamma, Mach, Theta : Real; Branch : Shock_Branch) return F.Result;
   --  Measured overloads of the functions above: one measured number per
   --  input, in plain-call order; the nominal value is the plain result.
   function Oblique_Shock_Wave_Angle
     (Gamma, Mach, Theta : F.Measured; Branch : Shock_Branch)
      return F.Measured_Result;
   function Oblique_Shock_Wave_Angle
     (Gamma, Mach, Theta : F.Measured;
      Branch             : Shock_Branch;
      R                  : F.Correlation)
      return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 3
       and then R'Length (2) = 3
       and then R'First (1) = 1
       and then R'First (2) = 1;
end Ricemath_Oblique_Wave;
