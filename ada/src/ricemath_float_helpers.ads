--  Copyright (c) 2026 Kevin J. Rice
--  Native elementary functions implement the float operations outside SPARK.

generic
   type Real is digits <>;
   Wide_NaN, Wide_Infinity : Long_Float;
package Ricemath_Float_Helpers with SPARK_Mode => Off is
   function Sqrt (X : Real) return Real;
   function Exp (X : Real) return Real;
   function Exp_M1 (X : Real) return Real;
   function Ln (X : Real) return Real;
   function Ln_1p (X : Real) return Real;
   function Sin (X : Real) return Real;
   function Cos (X : Real) return Real;
   function Tan (X : Real) return Real;
   function Asin (X : Real) return Real;
   function Atan (X : Real) return Real;
   function Atan2 (X, Y : Real) return Real;
end Ricemath_Float_Helpers;
