with Ada.Unchecked_Conversion;
with Interfaces;

package body Ricemath_Fluid_Compressible.Numerics
  with SPARK_Mode => Off
is
   --  IEEE quiet NaN uses a bit conversion rather than invalid arithmetic.
   function Quiet_NaN return Real is
      function From_Bits is new
        Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);
   begin
      return Real (From_Bits (16#7FF8_0000_0000_0000#));
   end Quiet_NaN;
   NaN : constant Real := Quiet_NaN;
end Ricemath_Fluid_Compressible.Numerics;
