--  Copyright (c) 2026 Kevin J. Rice
with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Fluid_Compressible;
with Ricemath_Fanno;

separate (Run_Tests)
package body Fanno_Tests is
   type Counts is array (1 .. 6) of Natural;
   use AUnit.Assertions;
   use Ricemath_Fluid_Compressible;
   generic
      type Real is digits <>;
      with package F is new Numerics (Real);
      Path : String;
      Expected_Rows, Expected_Errors : Counts;
   package Precision_Tests is
      procedure Run;
   end Precision_Tests;
   package body Precision_Tests is
      package I is new Ricemath_Fanno (Real, F);
      package Replay is new Fixture_Reader.Replays (Real, F);
      type Operation is access function (G, M : Real) return F.Result;
      Functions : constant array (1 .. 6) of Operation :=
        [I.Fanno_Temperature_Ratio'Access,
         I.Fanno_Pressure_Ratio'Access,
         I.Fanno_Density_Ratio'Access,
         I.Fanno_Velocity_Ratio'Access,
         I.Fanno_Total_Pressure_Ratio'Access,
         I.Fanno_Friction_Parameter'Access];
      function Name (N : Positive) return String;
      function Name (N : Positive) return String
      is ("fanno_"
          & (case N is
               when 1      => "temperature_ratio",
               when 2      => "pressure_ratio",
               when 3      => "density_ratio",
               when 4      => "velocity_ratio",
               when 5      => "total_pressure_ratio",
               when others => "friction_parameter"));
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
               Assert (Rows = Expected_Rows (N), "replay count");
               Actual (N) := Errors;
               Replay.Run (T, Function_Name, Evaluate'Access);
            end;
         end loop;
         Assert (Actual = Expected_Errors, "replay error counts");
      end Replay_All;
      procedure Properties;
      procedure Properties is
         type Values is array (Positive range <>) of Real;
         Gammas          : constant Values :=
           [F.From_F64 (1.4), F.From_F64 (1.1), F.From_F64 (5.0 / 3.0)];
         Temp, P, Rho, V : Real;
      begin
         --  Given a sonic state, when evaluated, then ratios are one.
         for G of Gammas loop
            for N in 1 .. 5 loop
               Assert
                 (abs (Value (N, G, 1.0) - 1.0) <= 4.0 * F.Epsilon,
                  "sonic ratio");
            end loop;
            Assert (Value (6, G, 1.0) = 0.0, "sonic friction");
            --  Given duct states, when evaluated, then mass and gas laws hold.
            for M of Values'[0.2, 0.8, 2.0, 5.0] loop
               Temp := Value (1, G, M);
               P := Value (2, G, M);
               Rho := Value (3, G, M);
               V := Value (4, G, M);
               Assert
                 (abs (Rho * Temp - P) <= 16.0 * F.Epsilon * abs P, "gas law");
               Assert
                 (abs (V * Rho - 1.0) <= 16.0 * F.Epsilon,
                  "mass conservation");
            end loop;
         end loop;
      end Properties;
      procedure Friction;
      procedure Friction is
         type Values is array (Positive range <>) of Real;
         G              : constant Real := F.From_F64 (1.4);
         H              : constant Real := (G - 1.0) * 0.5;
         Limit          : constant Real :=
           (G + 1.0) / (2.0 * G) * F.Ln ((G + 1.0) / (G - 1.0)) - 1.0 / G;
         M, U, Expected : Real;
      begin
         for Mach of Values'[0.5, 2.0] loop
            Assert (Value (6, G, Mach) > 0.0, "positive friction");
         end loop;
         Assert
           (Value (6, G, F.From_F64 (1.0E4)) < Limit,
            "below supersonic limit");
         --  Exercise the private remainder series through the public relation.
         for Input_U of Values'[-0.25, -0.1, 0.0, 0.1, 0.25] loop
            M := F.Sqrt ((1.0 + Input_U) / (1.0 - Input_U * H));
            U := ((M - 1.0) * (M + 1.0)) / (1.0 + H * M * M);
            Expected :=
              (G + 1.0)
              / (2.0 * G)
              * (F.Ln_1p (U) - U)
              + U * ((M - 1.0) * (M + 1.0)) / (M * M) / G;
            Assert
              (abs (Value (6, G, M) - Expected) <= 8.0 * F.Epsilon,
               "series matches logarithm");
         end loop;
      end Friction;
      procedure Errors;
      procedure Errors is
         type Values is array (Positive range <>) of Real;
         Inf : constant Real := F.From_F64 (IEEE_Bits.Infinity);
         G   : constant Real := F.From_F64 (1.4);
      begin
         for Fn of Functions loop
            for Bad_G of Values'[0.0, 0.5, 1.0, -1.0, F.NaN, Inf, -Inf] loop
               Error_Is
                 (Fn (Bad_G, F.NaN),
                  Invalid_Input,
                  "gamma",
                  "must be finite and greater than 1");
            end loop;
         end loop;
         for N in Functions'Range loop
            for M of Values'[-1.0, F.NaN, Inf, -Inf] loop
               Error_Is
                 (Functions (N) (G, M),
                  Invalid_Input,
                  "mach",
                  (if N = 1 or N = 4
                   then "must be finite and at least 0"
                   else "must be finite and greater than 0"));
            end loop;
            for M of Values'[0.0, Real'Copy_Sign (0.0, -1.0)] loop
               if N = 1 then
                  Assert
                    (Value (N, G, M) = (G + 1.0) * 0.5,
                     "zero Mach temperature");
               elsif N = 4 then
                  Assert (Value (N, G, M) = 0.0, "zero Mach velocity");
               else
                  Error_Is
                    (Functions (N) (G, M),
                     Invalid_Input,
                     "mach",
                     "must be finite and greater than 0");
               end if;
            end loop;
         end loop;
      end Errors;
      procedure Run is
      begin
         Replay_All;
         Properties;
         Friction;
         Errors;
      end Run;
   end Precision_Tests;
   package Narrow is new
     Precision_Tests
       (Float,
        Float_32,
        "tests/fixtures/values_f32.tsv",
        [117, 117, 122, 121, 122, 122],
        [7, 14, 14, 7, 29, 14]);
   package Wide is new
     Precision_Tests
       (Long_Float,
        Float_64,
        "tests/fixtures/values.tsv",
        [121, 122, 122, 121, 122, 122],
        [7, 14, 14, 7, 23, 14]);
   procedure Run is
   begin
      Narrow.Run;
      Wide.Run;
   end Run;
end Fanno_Tests;
