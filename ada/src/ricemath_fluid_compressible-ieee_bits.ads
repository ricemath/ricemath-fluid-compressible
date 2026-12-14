with Ada.Unchecked_Conversion;
with Interfaces;

package Ricemath_Fluid_Compressible.IEEE_Bits
  with SPARK_Mode => Off
is
   --  IEEE bit conversion creates a quiet NaN without invalid arithmetic.
   function From_Bits is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);
   Quiet_NaN : constant Long_Float := From_Bits (16#7FF8_0000_0000_0000#);
end Ricemath_Fluid_Compressible.IEEE_Bits;
