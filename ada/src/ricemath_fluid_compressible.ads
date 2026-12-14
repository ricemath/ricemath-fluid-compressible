--  Copyright (c) 2026 Kevin J. Rice

package Ricemath_Fluid_Compressible
  with SPARK_Mode => On
is
   Version : constant String := "0.1.1";

   type Status_Kind is (Success, Invalid_Input, No_Value, No_Convergence);
   subtype Error_Kind is Status_Kind range Invalid_Input .. No_Convergence;

   --  Length discriminants keep error text in the value, without allocation.
   type Error
     (Kind          : Error_Kind;
      Name_Length   : Natural;
      Reason_Length : Natural)
   is record
      Reason : String (1 .. Reason_Length);
      case Kind is
         when Invalid_Input =>
            Name : String (1 .. Name_Length);

         when No_Value | No_Convergence =>
            null;
      end case;
   end record;

   function Display (Item : Error) return String;

   type Regime is (Subsonic, Supersonic);
   type Shock_Branch is (Weak, Strong);
end Ricemath_Fluid_Compressible;
