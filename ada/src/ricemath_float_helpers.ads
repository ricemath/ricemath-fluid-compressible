--  Copyright (c) 2026 Kevin J. Rice

generic
   type Real is digits <>;
   NaN, Infinity, Pi : Real;
package Ricemath_Float_Helpers with SPARK_Mode => Off is
   function Exp (X : Real) return Real;
   function Exp_M1 (X : Real) return Real;
   function Ln_1p (X : Real) return Real;
   function Atan2 (X, Y : Real) return Real;
end Ricemath_Float_Helpers;
