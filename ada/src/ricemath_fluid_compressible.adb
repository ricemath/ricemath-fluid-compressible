package body Ricemath_Fluid_Compressible
  with SPARK_Mode => On
is
   function Display (Item : Error) return String is
   begin
      case Item.Kind is
         when Invalid_Input  =>
            return "invalid input " & Item.Name & ": " & Item.Reason;

         when No_Value       =>
            return "no value: " & Item.Reason;

         when No_Convergence =>
            return "no convergence: " & Item.Reason;
      end case;
   end Display;
end Ricemath_Fluid_Compressible;
