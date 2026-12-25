with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Float_Helpers;
--  Copyright (c) 2026 Kevin J. Rice
with Ada.Unchecked_Conversion;
with Interfaces;

package Ricemath_Fluid_Compressible
  with SPARK_Mode => On
is
   Version : constant String := "0.1.2";
   type Status_Kind is (Success, Invalid_Input, No_Value, No_Convergence);
   subtype Error_Kind is Status_Kind range Invalid_Input .. No_Convergence;
   --  Leave space for Display prefixes and both text fields.
   subtype Text_Length is Natural range 0 .. Natural'Last / 4;
   --  Length discriminants keep error text in the value, without allocation.
   type Error
     (Kind                       : Error_Kind;
      Name_Length, Reason_Length : Text_Length)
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
      Input            : String (1 .. Input_Length);
      Expected, Actual : Interfaces.Unsigned_64;
   end record;
   function Display (Item : Batch_Error) return String;
   type Regime is (Subsonic, Supersonic);
   type Shock_Branch is (Weak, Strong);
   package IEEE_Bits
     with SPARK_Mode => Off
   is
      --  IEEE bit conversion creates a quiet NaN without invalid arithmetic.
      function From_Bits is new
        Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);
      Infinity  : constant Long_Float := From_Bits (16#7FF0_0000_0000_0000#);
      Quiet_NaN : constant Long_Float := From_Bits (16#7FF8_0000_0000_0000#);
   end IEEE_Bits;
   generic
      type Real is digits <>;
   package Numerics with SPARK_Mode => Off is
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
      package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
      package Helpers is new
        Ricemath_Float_Helpers (Real, NaN, Real'Base (IEEE_Bits.Infinity), Pi);
      function From_F64 (X : Long_Float) return Real
      is (Real'Base (X));
      function To_F64 (X : Real) return Long_Float
      is (Long_Float (X));
      function Abs_Value (X : Real) return Real
      is (abs X);
      function Minimum (X, Y : Real) return Real
      is (if X < Y then X else Y);
      function Maximum (X, Y : Real) return Real
      is (if X > Y then X else Y);
      function Is_NaN (X : Real) return Boolean
      is (X /= X);
      function Is_Finite (X : Real) return Boolean
      is (X >= -Max and then X <= Max);
      function Sqrt (X : Real) return Real
      is (if X < 0.0 or else Is_NaN (X)
          then NaN
          elsif not Is_Finite (X)
          then X
          else Math.Sqrt (X));
      function Exp (X : Real) return Real renames Helpers.Exp;
      function Exp_M1 (X : Real) return Real renames Helpers.Exp_M1;
      function Ln (X : Real) return Real
      is (if X < 0.0 or else Is_NaN (X)
          then NaN
          elsif X = 0.0
          then -Real'Base (IEEE_Bits.Infinity)
          elsif not Is_Finite (X)
          then X
          else Math.Log (X));
      function Ln_1p (X : Real) return Real renames Helpers.Ln_1p;
      function Sin (X : Real) return Real
      is (if Is_Finite (X) then Math.Sin (X) else NaN);
      function Cos (X : Real) return Real
      is (if Is_Finite (X) then Math.Cos (X) else NaN);
      function Tan (X : Real) return Real
      is (if Is_Finite (X) then Math.Tan (X) else NaN);
      function Asin (X : Real) return Real
      is (if abs X <= 1.0 then Math.Arcsin (X) else NaN);
      function Atan (X : Real) return Real
      is (Helpers.Atan2 (X, 1.0));
      function Atan2 (X, Y : Real) return Real renames Helpers.Atan2;
      type Result
        (Ok                         : Boolean;
         Kind                       : Error_Kind;
         Name_Length, Reason_Length : Text_Length)
      is record
         case Ok is
            when True =>
               Value : Real;

            when False =>
               Failure : Error (Kind, Name_Length, Reason_Length);
         end case;
      end record;
      --  Uncertainty types. Plain calls do not use them.
      --  A measured number: nominal value and standard deviation.
      type Measured is record
         Value, Std_Dev : Real;
      end record;
      type Gradient is array (Positive range <>) of Real;
      --  Correlation matrix of the inputs; no rows means identity.
      type Correlation is array (Positive range <>, Positive range <>) of Real;
      Max_Input_Name  : constant := 16;
      --  A note: near_limit names the input whose two-deviation interval
      --  leaves the range of the function.
      type Note is record
         Near_Limit   : Boolean := False;
         Input_Length : Natural range 0 .. Max_Input_Name := 0;
         Input        : String (1 .. Max_Input_Name) := [others => ' '];
      end record;
      function Image (Item : Note) return String
      is (if Item.Near_Limit
          then "near_limit: " & Item.Input (1 .. Item.Input_Length)
          else "");
      type Measured_Result
        (Ok                         : Boolean;
         Kind                       : Error_Kind;
         Name_Length, Reason_Length : Text_Length;
         Count                      : Natural)
      is record
         case Ok is
            when True =>
               Item   : Measured;
               Grad   : Gradient (1 .. Count);
               Remark : Note;

            when False =>
               Failure : Error (Kind, Name_Length, Reason_Length);
         end case;
      end record;
      --  Several measured outputs of one call. Items holds the outputs in
      --  plain-call order. Grad holds the gradient of output i with respect
      --  to input j at (i - 1) * Inputs + j. Cov holds the covariance of
      --  outputs i and j at (i - 1) * Outputs + j.
      type Measured_Array is array (Positive range <>) of Measured;
      type Measured_Set_Result
        (Ok                             : Boolean;
         Kind                           : Error_Kind;
         Name_Length, Reason_Length     : Text_Length;
         Outputs, Grad_Count, Cov_Count : Natural)
      is record
         case Ok is
            when True =>
               Items  : Measured_Array (1 .. Outputs);
               Grad   : Gradient (1 .. Grad_Count);
               Cov    : Gradient (1 .. Cov_Count);
               Remark : Note;

            when False =>
               Failure : Error (Kind, Name_Length, Reason_Length);
         end case;
      end record;
   end Numerics;
   package Float_32 is new Numerics (Float);
   package Float_64 is new Numerics (Long_Float);
end Ricemath_Fluid_Compressible;
