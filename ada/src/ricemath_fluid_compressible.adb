package body Ricemath_Fluid_Compressible
  with SPARK_Mode => On
is
   function Display (Item : Error) return String
   is (case Item.Kind is
         when Invalid_Input  =>
           "invalid input " & Item.Name & ": " & Item.Reason,
         when No_Value       => "no value: " & Item.Reason,
         when No_Convergence => "no convergence: " & Item.Reason);
   function Display (Item : Batch_Error) return String is
      Actual   : constant String := Interfaces.Unsigned_64'Image (Item.Actual);
      Expected : constant String :=
        Interfaces.Unsigned_64'Image (Item.Expected);
   begin
      return
        Item.Input
        & " length "
        & Actual (2 .. Actual'Last)
        & ", expected "
        & Expected (2 .. Expected'Last);
   end Display;
end Ricemath_Fluid_Compressible;
