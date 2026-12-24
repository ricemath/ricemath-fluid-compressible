--  Copyright (c) 2026 Kevin J. Rice
with Ricemath_Fluid_Compressible; use Ricemath_Fluid_Compressible;

package body Ricemath_Uncertainty is
   function Check_Std_Dev (Name : String; U : Real) return F.Result is
      Reason : constant String := "must be finite and at least 0";
      Field  : constant String := "std_dev";
   begin
      if F.Is_Finite (U) and then U >= F.Zero then
         return (True, No_Value, 0, 0, F.Zero);
      end if;
      return
        (False,
         Invalid_Input,
         Field'Length + Name'Length + 3,
         Reason'Length,
         (Invalid_Input,
          Field'Length + Name'Length + 3,
          Reason'Length,
          Reason,
          Field & " (" & Name & ")"));
   end Check_Std_Dev;

   function Variance_Sum (G, U : F.Gradient) return Real;
   function Variance_Sum (G, U : F.Gradient) return Real is
      Sum : Real := F.Zero;
   begin
      for I in G'Range loop
         Sum := Sum + (G (I) * U (I)) * (G (I) * U (I));
      end loop;
      return Sum;
   end Variance_Sum;

   function Std_Dev (G, U : F.Gradient) return Real is
      V : constant Real := Variance_Sum (G, U);
   begin
      return (if V > F.Zero then F.Sqrt (V) else F.Zero);
   end Std_Dev;

   function Std_Dev (G, U : F.Gradient; R : F.Correlation) return Real is
      Sum : Real := F.Zero;
   begin
      for I in G'Range loop
         for J in G'Range loop
            Sum := Sum + (G (I) * G (J) * U (I) * U (J)) * R (I, J);
         end loop;
      end loop;
      return (if Sum > F.Zero then F.Sqrt (Sum) else F.Zero);
   end Std_Dev;

   function Build
     (Nominal : Real;
      G, U    : F.Gradient;
      Names   : String;
      Lows    : F.Gradient;
      Values  : F.Gradient;
      R       : F.Correlation) return F.Measured_Result
   is
      Remark : F.Note;
      Start  : Positive := Names'First;
      Index  : Positive := 1;
      Sigma  : Real;
   begin
      for K in Names'Range loop
         if Names (K) = ',' or else K = Names'Last then
            declare
               Stop : constant Natural :=
                 (if Names (K) = ',' then K - 1 else K);
            begin
               if not Remark.Near_Limit
                 and then Index <= Values'Last
                 and then Values (Index) - F.Two * U (Index) < Lows (Index)
                 and then U (Index) > F.Zero
               then
                  Remark.Near_Limit := True;
                  Remark.Input_Length :=
                    Natural'Min (Stop - Start + 1, F.Max_Input_Name);
                  Remark.Input (1 .. Remark.Input_Length) :=
                    Names (Start .. Start + Remark.Input_Length - 1);
               end if;
               Start := Positive'Min (K + 1, Names'Last);
               Index := Index + 1;
            end;
         end if;
      end loop;
      Sigma :=
        (if R'Length (1) = 0 then Std_Dev (G, U) else Std_Dev (G, U, R));
      return (True, No_Value, 0, 0, G'Length, (Nominal, Sigma), G, Remark);
   end Build;
end Ricemath_Uncertainty;
