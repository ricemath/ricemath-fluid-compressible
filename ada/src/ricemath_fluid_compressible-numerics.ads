with Ricemath_Fluid_Compressible.IEEE_Bits;

generic
   type Real is digits <>;
package Ricemath_Fluid_Compressible.Numerics with SPARK_Mode => Off is
   --  Floating-point constants and IEEE NaN bits are outside SPARK proof.
   Zero            : constant Real := 0.0;
   One             : constant Real := 1.0;
   Two             : constant Real := 2.0;
   Half            : constant Real := 0.5;
   Pi_64           : constant Long_Float := 16#3.243F6A8885A30#;
   Half_Pi_64      : constant Long_Float := 16#1.921FB54442D18#;
   Pi              : constant Real := Real (Pi_64);
   Frac_Pi_2       : constant Real := Real (Half_Pi_64);
   Epsilon         : constant Real := Real'Model_Epsilon;
   Max             : constant Real := Real'Last;
   Min_Positive    : constant Real := Real'Model_Small;
   Mantissa_Digits : constant Positive := Real'Machine_Mantissa;
   NaN             : constant Real := Real (IEEE_Bits.Quiet_NaN);

   type Result
     (Ok            : Boolean;
      Kind          : Error_Kind;
      Name_Length   : Text_Length;
      Reason_Length : Text_Length)
   is record
      case Ok is
         when True =>
            Value : Real;

         when False =>
            Failure : Error (Kind, Name_Length, Reason_Length);
      end case;
   end record;
end Ricemath_Fluid_Compressible.Numerics;
