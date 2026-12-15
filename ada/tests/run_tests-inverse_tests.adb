--  Copyright (c) 2026 Kevin J. Rice
with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Fluid_Compressible;
with Ricemath_Fanno;
with Ricemath_Isentropic;
with Ricemath_Fanno_Inverse;
with Ricemath_Isentropic_Inverse;

separate (Run_Tests)
package body Inverse_Tests is
   use AUnit.Assertions;
   use Ricemath_Fluid_Compressible;
   type Counts is array (1 .. 8) of Natural;
   type Indices is array (Positive range <>) of Positive;
   generic
      type Real is digits <>;
      with package F is new Numerics (Real);
      Path : String;
      Expected_Rows, Expected_Errors : Counts;
   package Precision_Tests is
      procedure Run;
   end Precision_Tests;
   package body Precision_Tests is
      package A is new Ricemath_Fanno_Inverse (Real, F);
      package B is new Ricemath_Isentropic_Inverse (Real, F);
      package C is new Ricemath_Fanno (Real, F);
      package D is new Ricemath_Isentropic (Real, F);
      package Replay is new Fixture_Reader.Replays (Real, F);
      type Values is array (Positive range <>) of Real;
      T            : constant Fixture_Reader.Table :=
        Fixture_Reader.Read (Path);
      Active       : Positive := 1;
      Rows, Errors : Counts := [others => 0];
      function Name (N : Positive) return String
      is ((if N <= 4 then "fanno_mach_from_" else "isentropic_mach_from_")
          & (case N is
               when 1      => "friction_parameter",
               when 2      => "total_pressure_ratio",
               when 3 | 5  => "temperature_ratio",
               when 4 | 6  => "pressure_ratio",
               when 7      => "density_ratio",
               when others => "area_ratio"));
      function Inverse
        (N : Positive; G, V : Real; Branch : Regime) return F.Result;
      function Inverse
        (N : Positive; G, V : Real; Branch : Regime) return F.Result is
      begin
         return
           (case N is
              when 1      =>
                A.Fanno_Mach_From_Friction_Parameter (G, V, Branch),
              when 2      =>
                A.Fanno_Mach_From_Total_Pressure_Ratio (G, V, Branch),
              when 3      => A.Fanno_Mach_From_Temperature_Ratio (G, V),
              when 4      => A.Fanno_Mach_From_Pressure_Ratio (G, V),
              when 5      => B.Isentropic_Mach_From_Temperature_Ratio (G, V),
              when 6      => B.Isentropic_Mach_From_Pressure_Ratio (G, V),
              when 7      => B.Isentropic_Mach_From_Density_Ratio (G, V),
              when others => B.Isentropic_Mach_From_Area_Ratio (G, V, Branch));
      end Inverse;
      function Forward (N : Positive; G, M : Real) return F.Result;
      function Forward (N : Positive; G, M : Real) return F.Result is
      begin
         return
           (case N is
              when 1      => C.Fanno_Friction_Parameter (G, M),
              when 2      => C.Fanno_Total_Pressure_Ratio (G, M),
              when 3      => C.Fanno_Temperature_Ratio (G, M),
              when 4      => C.Fanno_Pressure_Ratio (G, M),
              when 5      => D.Isentropic_Temperature_Ratio (G, M),
              when 6      => D.Isentropic_Pressure_Ratio (G, M),
              when 7      => D.Isentropic_Density_Ratio (G, M),
              when others => D.Isentropic_Area_Ratio (G, M));
      end Forward;
      function Evaluate (Row : Positive) return F.Result;
      function Evaluate (Row : Positive) return F.Result is
      begin
         Rows (Active) := Rows (Active) + 1;
         if Fixture_Reader.Field (T, Row, "error") /= "-" then
            Errors (Active) := Errors (Active) + 1;
         end if;
         return
           Inverse
             (Active,
              F.From_F64 (Fixture_Reader.Number (T, Row, "gamma")),
              F.From_F64 (Fixture_Reader.Number (T, Row, "a1")),
              (if Fixture_Reader.Field (T, Row, "branch") = "subsonic"
               then Subsonic
               else Supersonic));
      end Evaluate;
      procedure Round_Trips;
      procedure Round_Trips is
         Gammas : constant Values :=
           [F.From_F64 (1.4), F.From_F64 (1.1), F.From_F64 (5.0 / 3.0)];
         --  In f32 the forward ratio loses digits near zero Mach.
         --  Propagate its rounding through dM/dr, proportional to 1/M.
         function Bound (G, M : Real) return Real
         is (if Real'Machine_Mantissa = 24
             then 4.0 * F.Epsilon * (1.0 + M * M) / ((G - 1.0) * M)
             else F.From_F64 (1.0E-10) * M);
      begin
         --  Given forward ratios, when inverted, then Mach is recovered.
         for G of Gammas loop
            for M of Values'[F.From_F64 (0.05), 0.5, 2.0, 8.0] loop
               for N in 1 .. 8 loop
                  declare
                     V : constant F.Result := Forward (N, G, M);
                     R : constant F.Result :=
                       Inverse
                         (N,
                          G,
                          V.Value,
                          (if M < 1.0 then Subsonic else Supersonic));
                  begin
                     Assert (R.Ok, "round trip returns a value");
                     Assert
                       (abs (R.Value - M) <= Bound (G, M),
                        Name (N)
                        & " g="
                        & G'Image
                        & " m="
                        & M'Image
                        & " actual="
                        & R.Value'Image);
                  end;
               end loop;
            end loop;
         end loop;
      end Round_Trips;
      procedure Boundaries;
      procedure Boundaries is
         G     : constant Real := F.From_F64 (1.4);
         Limit : constant Real :=
           (G + 1.0) / (2.0 * G) * F.Ln ((G + 1.0) / (G - 1.0)) - 1.0 / G;
         procedure Missing (N : Positive; V : Real; Branch : Regime);
         procedure Missing (N : Positive; V : Real; Branch : Regime) is
            R : constant F.Result := Inverse (N, G, V, Branch);
         begin
            Assert (not R.Ok and then R.Kind = No_Value, "physical range");
            Assert
              (R.Failure.Reason
               = (if N <= 4
                  then "no finite Mach number of the branch gives the value"
                  else "no Mach number gives a ratio below 1"),
               "range text");
         end Missing;
      begin
         --  Given sonic inputs, when inverted, then branches meet at one.
         for Branch in Regime loop
            for N of Indices'[1, 2, 8] loop
               declare
                  R : constant F.Result :=
                    Inverse (N, G, (if N = 1 then 0.0 else 1.0), Branch);
               begin
                  Assert
                    (R.Ok and then abs (R.Value - 1.0) <= F.Epsilon,
                     "sonic branch");
               end;
            end loop;
            for N in 2 .. 8 loop
               if N /= 3 and N /= 4 then
                  Missing (N, 0.5, Branch);
               end if;
            end loop;
         end loop;
         Missing (1, 1.0, Supersonic);
         Missing (1, Limit, Supersonic);
         Missing (3, 0.0, Subsonic);
         Missing (3, F.From_F64 (1.3), Subsonic);
         Missing (4, 0.0, Subsonic);
         declare
            R : constant F.Result := Inverse (3, 3.0, 2.0, Subsonic);
            Z : constant F.Result := Inverse (5, G, 1.0, Subsonic);
         begin
            Assert (R.Ok and then R.Value = 0.0, "maximum temperature");
            Assert (Z.Ok and then Z.Value = 0.0, "stagnant temperature");
         end;
      end Boundaries;
      procedure Invalid_Inputs;
      procedure Invalid_Inputs is
         Inf : constant Real := F.From_F64 (IEEE_Bits.Infinity);
         procedure Check (R : F.Result; Field, Reason : String);
         procedure Check (R : F.Result; Field, Reason : String) is
         begin
            Assert (not R.Ok and then R.Kind = Invalid_Input, "invalid kind");
            Assert (R.Failure.Name = Field, "validation order");
            Assert (R.Failure.Reason = Reason, "validation text");
         end Check;
      begin
         --  Given invalid arguments, when called, then gamma is checked first.
         for N in 1 .. 8 loop
            for Branch in Regime loop
               for G of Values'[0.0, 1.0, -1.0, F.NaN, Inf, -Inf] loop
                  Check
                    (Inverse (N, G, F.NaN, Branch),
                     "gamma",
                     "must be finite and greater than 1");
               end loop;
               for V of Values'[-1.0, F.NaN, Inf, -Inf] loop
                  Check
                    (Inverse (N, F.From_F64 (1.4), V, Branch),
                     (if N = 1 then "value" else "ratio"),
                     "must be finite and at least 0");
               end loop;
            end loop;
         end loop;
      end Invalid_Inputs;
      procedure Run is
      begin
         --  Given fixtures, when replayed, then O, X and errors agree.
         for N in 1 .. 8 loop
            Active := N;
            Replay.Run (T, Name (N), Evaluate'Access);
         end loop;
         Assert (Rows = Expected_Rows, "all fixture rows");
         Assert (Errors = Expected_Errors, "all fixture errors");
         Round_Trips;
         Boundaries;
         Invalid_Inputs;
      end Run;
   end Precision_Tests;
   package Narrow is new
     Precision_Tests
       (Float,
        Float_32,
        "tests/fixtures/values_f32.tsv",
        [115, 118, 127, 115, 121, 110, 112, 118],
        [13, 19, 21, 13, 13, 13, 13, 19]);
   package Wide is new
     Precision_Tests
       (Long_Float,
        Float_64,
        "tests/fixtures/values.tsv",
        [115, 121, 127, 115, 121, 115, 115, 121],
        [13, 19, 20, 13, 13, 13, 13, 19]);
   procedure Run is
   begin
      Narrow.Run;
      Wide.Run;
   end Run;
end Inverse_Tests;
