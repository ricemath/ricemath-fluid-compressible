--  Copyright (c) 2026 Kevin J. Rice
with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Fluid_Compressible;
with Ricemath_Isentropic;

separate (Run_Tests)
package body Isentropic_Tests is
   type Counts is array (1 .. 4) of Natural;
   use AUnit.Assertions;
   use Ricemath_Fluid_Compressible;
   generic
      type Real is digits <>;
      with package F is new Numerics (Real);
      Path : String;
      Expected_Errors : Counts;
   package Precision_Tests is
      procedure Run;
   end Precision_Tests;
   package body Precision_Tests is
      package I is new Ricemath_Isentropic (Real, F);
      package Replay is new Fixture_Reader.Replays (Real, F);
      type Operation is access function (G, M : Real) return F.Result;
      Functions : constant array (1 .. 4) of Operation :=
        [I.Isentropic_Temperature_Ratio'Access,
         I.Isentropic_Pressure_Ratio'Access,
         I.Isentropic_Density_Ratio'Access,
         I.Isentropic_Area_Ratio'Access];
      function Name (N : Positive) return String;
      function Name (N : Positive) return String
      is ("isentropic_"
          & (case N is
               when 1      => "temperature",
               when 2      => "pressure",
               when 3      => "density",
               when others => "area")
          & "_ratio");
      T         : constant Fixture_Reader.Table := Fixture_Reader.Read (Path);
      Active    : Positive := 1;
      function Evaluate (Row : Positive) return F.Result;
      function Evaluate (Row : Positive) return F.Result is
      begin
         return
           Functions (Active)
             (F.From_F64 (Fixture_Reader.Number (T, Row, "gamma")),
              F.From_F64 (Fixture_Reader.Number (T, Row, "a1")));
      end Evaluate;
      function Value (N : Positive; G, M : Real) return Real;
      function Value (N : Positive; G, M : Real) return Real is
         R : constant F.Result := Functions (N) (G, M);
      begin
         Assert (R.Ok, "property needs a finite value");
         return R.Value;
      end Value;
      procedure Error_Is
        (R : F.Result; Kind : Error_Kind; Name, Reason : String);
      procedure Error_Is
        (R : F.Result; Kind : Error_Kind; Name, Reason : String) is
      begin
         Assert (not R.Ok and then R.Failure.Kind = Kind, "error kind");
         Assert (R.Failure.Reason = Reason, "Rust error reason");
         if Kind = Invalid_Input then
            Assert (R.Failure.Name = Name, "first invalid input");
         end if;
      end Error_Is;
      procedure Replay_All;
      procedure Replay_All is
         Actual : Counts;
      begin
         for N in Functions'Range loop
            Active := N;
            declare
               Function_Name : constant String := Name (N);
               Rows, Errors  : Natural := 0;
            begin
               for Row in 1 .. T.Rows loop
                  if Fixture_Reader.Field (T, Row, "function") = Function_Name
                  then
                     Rows := Rows + 1;
                     if Fixture_Reader.Field (T, Row, "error") /= "-" then
                        Errors := Errors + 1;
                     end if;
                  end if;
               end loop;
               Assert (Rows = (if N = 4 then 122 else 121), "replay count");
               Actual (N) := Errors;
               Replay.Run (T, Function_Name, Evaluate'Access);
            end;
         end loop;
         Assert (Actual = Expected_Errors, "replay error counts");
      end Replay_All;
      procedure Properties;
      procedure Properties is
         type Values is array (Positive range <>) of Real;
         Gammas                       : constant Values :=
           [F.From_F64 (1.4),
            F.From_F64 (1.1),
            F.From_F64 (5.0 / 3.0),
            1.0 + 1.0 / 1_048_576.0];
         Machs                        : constant Values :=
           [0.01, 0.3, 1.0, 2.5, 7.0];
         Sides                        :
           constant array (1 .. 2, 1 .. 5) of Real :=
             [[0.01, 0.1, 0.5, 0.9, 0.999], [1.001, 1.1, 2.0, 5.0, 20.0]];
         Previous, A, Temp, P, Rho, K : Real;
      begin
         for G of Gammas loop
            for N in 1 .. 3 loop
               Assert (Value (N, G, 0.0) = 1.0, "Mach zero");
               Assert (Value (N, G, -0.0) = 1.0, "negative zero");
            end loop;
            Assert (Value (4, G, 1.0) = 1.0, "sonic area");
            for M of Machs loop
               Temp := Value (1, G, M);
               P := Value (2, G, M);
               Rho := Value (3, G, M);
               K := 64.0 * (1.0 + abs F.Ln (P));
               Assert
                 (abs (Rho * Temp - P) <= K * F.Epsilon * abs P, "gas law");
            end loop;
            for Side in 1 .. 2 loop
               Previous := (if Side = 1 then F.Max else 1.0);
               for J in 1 .. 5 loop
                  A := Value (4, G, Sides (Side, J));
                  Assert
                    (A > 1.0
                     and then (if Side = 1
                               then A < Previous
                               else A > Previous),
                     "area minimum and both branches");
                  Previous := A;
               end loop;
            end loop;
         end loop;
         for M of Values'[0.1, 1.0, 3.0] loop
            P := Value (2, Gammas (4), M);
            Assert
              (abs (P / F.Exp (M * M / 2.0) - 1.0) < 1.0E-5 * (1.0 + M**4),
               "gamma near one");
         end loop;
         Temp := Value (1, F.From_F64 (1.4), 1.0E10);
         Assert
           (abs (Temp / 2.0E19 - 1.0) < 4.0 * F.Epsilon,
            "large Mach temperature");
      end Properties;
      procedure Errors;
      procedure Errors is
         type Values is array (Positive range <>) of Real;
         Inf : constant Real := F.From_F64 (IEEE_Bits.Infinity);
      begin
         for Fn of Functions loop
            for G of Values'[0.5, 1.0, -1.0, F.NaN, Inf, -Inf] loop
               Error_Is
                 (Fn (G, -1.0),
                  Invalid_Input,
                  "gamma",
                  "must be finite and greater than 1");
            end loop;
         end loop;
         for N in Functions'Range loop
            for M of Values'[-1.0, F.NaN, Inf, -Inf] loop
               Error_Is
                 (Functions (N) (F.From_F64 (1.4), M),
                  Invalid_Input,
                  "mach",
                  (if N = 4
                   then "must be finite and greater than 0"
                   else "must be finite and at least 0"));
            end loop;
            Error_Is
              (Functions (N) (F.From_F64 (1.4), F.Max),
               No_Value,
               "",
               "the result is not a finite value of the type");
         end loop;
         Error_Is
           (Functions (4) (F.From_F64 (1.4), 0.0),
            Invalid_Input,
            "mach",
            "must be finite and greater than 0");
         if Real'Machine_Mantissa = 24 then
            Error_Is
              (Functions (2) (F.From_F64 (1.4), 1.0E20),
               No_Value,
               "",
               "the result is not a finite value of the type");
         end if;
      end Errors;
      procedure Run is
      begin
         Replay_All;
         if Real'Machine_Mantissa = 53 then
            Properties;
         end if;
         Errors;
      end Run;
   end Precision_Tests;
   package Narrow is new
     Precision_Tests
       (Float,
        Float_32,
        "tests/fixtures/values_f32.tsv",
        [11, 24, 22, 29]);
   package Wide is new
     Precision_Tests
       (Long_Float,
        Float_64,
        "tests/fixtures/values.tsv",
        [7, 16, 16, 23]);
   procedure Compare_Precisions;
   procedure Compare_Precisions is
      package F32 renames Float_32;
      package F64 renames Float_64;
      package I32 is new Ricemath_Isentropic (Float, F32);
      package I64 is new Ricemath_Isentropic (Long_Float, F64);
      type Narrow_Op is access function (G, M : Float) return F32.Result;
      type Wide_Op is access function (G, M : Long_Float) return F64.Result;
      A : constant array (1 .. 3) of Narrow_Op :=
        [I32.Isentropic_Temperature_Ratio'Access,
         I32.Isentropic_Pressure_Ratio'Access,
         I32.Isentropic_Density_Ratio'Access];
      B : constant array (1 .. 3) of Wide_Op :=
        [I64.Isentropic_Temperature_Ratio'Access,
         I64.Isentropic_Pressure_Ratio'Access,
         I64.Isentropic_Density_Ratio'Access];
      type Values is array (Positive range <>) of Float;
   begin
      for G of Values'[1.4, 1.3, 5.0 / 3.0] loop
         for M of Values'[0.0, 0.5, 1.0, 2.0, 10.0] loop
            for N in A'Range loop
               declare
                  X : constant F32.Result := A (N) (G, M);
                  Y : constant F64.Result :=
                    B (N) (Long_Float (G), Long_Float (M));
               begin
                  Assert (X.Ok and Y.Ok, "precision comparison values");
                  Assert
                    (abs (Long_Float (X.Value) - Y.Value) / Y.Value
                     < 64.0 * Long_Float (F32.Epsilon),
                     "f32 agrees with f64");
               end;
            end loop;
         end loop;
      end loop;
   end Compare_Precisions;
   procedure Run is
   begin
      Narrow.Run;
      Wide.Run;
      Compare_Precisions;
   end Run;
end Isentropic_Tests;
