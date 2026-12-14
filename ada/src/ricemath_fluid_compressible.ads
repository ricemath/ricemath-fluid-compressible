--  Copyright (c) 2026 Kevin J. Rice

with Interfaces;

package Ricemath_Fluid_Compressible
  with SPARK_Mode => On
is
   Version : constant String := "0.1.1";

   type Status_Kind is (Success, Invalid_Input, No_Value, No_Convergence);
   subtype Error_Kind is Status_Kind range Invalid_Input .. No_Convergence;

   --  Leave space for Display prefixes and both text fields.
   subtype Text_Length is Natural range 0 .. Natural'Last / 4;

   --  Length discriminants keep error text in the value, without allocation.
   type Error
     (Kind          : Error_Kind;
      Name_Length   : Text_Length;
      Reason_Length : Text_Length)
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

   --  Batch shape errors are separate from per-lane computation errors.
   type Batch_Error_Kind is (Length_Mismatch);
   type Batch_Error
     (Kind         : Batch_Error_Kind;
      Input_Length : Text_Length)
   is record
      Input    : String (1 .. Input_Length);
      Expected : Interfaces.Unsigned_64;
      Actual   : Interfaces.Unsigned_64;
   end record;

   function Display (Item : Batch_Error) return String;

   type Regime is (Subsonic, Supersonic);
   type Shock_Branch is (Weak, Strong);
end Ricemath_Fluid_Compressible;
