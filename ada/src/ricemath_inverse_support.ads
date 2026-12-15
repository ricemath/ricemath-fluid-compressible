--  Copyright (c) 2026 Kevin J. Rice
with Ricemath_Fluid_Compressible;

generic
   type Real is digits <>;
   with package F is new Ricemath_Fluid_Compressible.Numerics (Real);
package Ricemath_Inverse_Support with SPARK_Mode => Off is
   --  IEEE arithmetic and elementary functions are outside SPARK proof.
   subtype Solve_Error is
     Ricemath_Fluid_Compressible.Error_Kind
       range Ricemath_Fluid_Compressible.No_Value
             .. Ricemath_Fluid_Compressible.No_Convergence;
   function Failure (Kind : Solve_Error; Reason : String) return F.Result;
   function Value (X : Real) return F.Result;
   function Inputs (Gamma, X : Real; Name : String := "ratio") return F.Result;
   function Solve
     (Evaluate : not null access function (X : Real) return F.Result;
      Target   : Real;
      Branch   : Ricemath_Fluid_Compressible.Regime) return F.Result;
end Ricemath_Inverse_Support;
