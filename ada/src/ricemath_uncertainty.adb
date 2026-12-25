--  Copyright (c) 2026 Kevin J. Rice
with Ricemath_Fluid_Compressible; use Ricemath_Fluid_Compressible;

package body Ricemath_Uncertainty is
   No_Rows : constant F.Correlation (1 .. 0, 1 .. 0) :=
     [others => [others => F.Zero]];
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

   function Numeric
     (X, U, Lows : F.Gradient; Names : String; R : F.Correlation)
      return F.Measured_Result
   is
      N      : constant Positive := X'Length;
      Levels : constant := 6;
      Base   : constant F.Result := Plain (X);
      G      : F.Gradient (1 .. N) := [others => F.Zero];
      Start  : Positive := Names'First;
      Index  : Positive := 1;

      function Fail (E : F.Result) return F.Measured_Result
      is (False, E.Kind, E.Name_Length, E.Reason_Length, 0, E.Failure);

      procedure Central
        (I : Positive; H : Real; D : out Real; Ok : out Boolean);
      procedure Central
        (I : Positive; H : Real; D : out Real; Ok : out Boolean)
      is
         XP : F.Gradient := X;
         XM : F.Gradient := X;
      begin
         XP (I) := X (I) + H;
         XM (I) := X (I) - H;
         declare
            RP : constant F.Result := Plain (XP);
            RM : constant F.Result := Plain (XM);
         begin
            Ok := RP.Ok and then RM.Ok;
            D := (if Ok then (RP.Value - RM.Value) / (F.Two * H) else F.Zero);
         end;
      end Central;

      function Derivative (I : Positive) return Real;
      function Derivative (I : Positive) return Real is
         T     : array (0 .. Levels, 0 .. Levels) of Real :=
           [others => [others => F.Zero]];
         H     : Real :=
           F.Half
           * F.Half
           * F.Half
           * F.Half
           * (if abs X (I) > F.Half then abs X (I) else F.Half);
         Ok    : Boolean := False;
         Best  : Real := F.Zero;
         Err   : Real := F.Zero;
         First : Boolean := True;
         P     : Real;
      begin
         for Try in 1 .. 60 loop
            Central (I, H, T (0, 0), Ok);
            exit when Ok;
            H := H * F.Half;
         end loop;
         for K in 1 .. Levels loop
            H := H * F.Half;
            Central (I, H, T (K, 0), Ok);
            P := F.One;
            for J in 1 .. K loop
               P := P * F.Two * F.Two;
               T (K, J) := (P * T (K, J - 1) - T (K - 1, J - 1)) / (P - F.One);
            end loop;
            if abs (T (K, K) - T (K - 1, K - 1)) < Err or else First then
               Err := abs (T (K, K) - T (K - 1, K - 1));
               Best := T (K, K);
               First := False;
            end if;
         end loop;
         return Best;
      end Derivative;
   begin
      if not Base.Ok then
         return Fail (Base);
      end if;
      for K in Names'Range loop
         if Names (K) = ',' or else K = Names'Last then
            declare
               Stop  : constant Natural :=
                 (if Names (K) = ',' then K - 1 else K);
               Check : constant F.Result :=
                 Check_Std_Dev (Names (Start .. Stop), U (Index));
            begin
               if not Check.Ok then
                  return Fail (Check);
               end if;
               Start := Positive'Min (K + 1, Names'Last);
               Index := Index + 1;
            end;
         end if;
      end loop;
      for I in 1 .. N loop
         G (I) := Derivative (I);
      end loop;
      return Build (Base.Value, G, U, Names, Lows, X, R);
   end Numeric;

   function Numeric_Inverse
     (X, U, Lows : F.Gradient; Names : String; R : F.Correlation)
      return F.Measured_Result
   is
      function By_Plain is new Numeric (Plain);
      function By_Forward is new Numeric (Forward);
      Base : constant F.Measured_Result := By_Plain (X, U, Lows, Names, R);
   begin
      if not Base.Ok then
         return Base;
      end if;
      declare
         Slope : constant F.Measured_Result :=
           By_Forward
             ([X (X'First), Base.Item.Value],
              [F.Zero, F.Zero],
              Lows,
              Names,
              No_Rows);
         Fx    : constant Real := Slope.Grad (2);
      begin
         if not Slope.Ok or else not F.Is_Finite (Fx) or else Fx = F.Zero then
            return Base;
         end if;
         return
           Build
             (Base.Item.Value,
              [-Slope.Grad (1) / Fx, F.One / Fx],
              U,
              Names,
              Lows,
              X,
              R);
      end;
   end Numeric_Inverse;

   function Numeric_Set
     (X, U, Lows : F.Gradient; Names : String; R : F.Correlation)
      return F.Measured_Set_Result
   is
      N     : constant Positive := X'Length;
      Items : F.Measured_Array (1 .. Outputs) := [others => (F.Zero, F.Zero)];
      Grad  : F.Gradient (1 .. Outputs * N) := [others => F.Zero];
      Cov   : F.Gradient (1 .. Outputs * Outputs) := [others => F.Zero];
      Note  : F.Note;

      function Weight (A, B : Positive) return Real
      is (if R'Length (1) = 0
          then (if A = B then F.One else F.Zero)
          else R (A, B));
   begin
      for K in 1 .. Outputs loop
         declare
            function One (V : F.Gradient) return F.Result
            is (Plain (V, K));
            function Run is new Numeric (One);
            Item : constant F.Measured_Result := Run (X, U, Lows, Names, R);
         begin
            if not Item.Ok then
               return
                 (False,
                  Item.Kind,
                  Item.Name_Length,
                  Item.Reason_Length,
                  Outputs,
                  Outputs * N,
                  Outputs * Outputs,
                  Item.Failure);
            end if;
            Items (K) := Item.Item;
            for J in 1 .. N loop
               Grad ((K - 1) * N + J) := Item.Grad (J);
            end loop;
            if Item.Remark.Near_Limit and then not Note.Near_Limit then
               Note := Item.Remark;
            end if;
         end;
      end loop;
      for A in 1 .. Outputs loop
         for B in 1 .. Outputs loop
            declare
               Sum : Real := F.Zero;
            begin
               for I in 1 .. N loop
                  for J in 1 .. N loop
                     Sum :=
                       Sum
                       + Grad ((A - 1) * N + I)
                         * Grad ((B - 1) * N + J)
                         * U (I)
                         * U (J)
                         * Weight (I, J);
                  end loop;
               end loop;
               Cov ((A - 1) * Outputs + B) := Sum;
            end;
         end loop;
      end loop;
      return
        (True,
         No_Value,
         0,
         0,
         Outputs,
         Outputs * N,
         Outputs * Outputs,
         Items,
         Grad,
         Cov,
         Note);
   end Numeric_Set;

end Ricemath_Uncertainty;
