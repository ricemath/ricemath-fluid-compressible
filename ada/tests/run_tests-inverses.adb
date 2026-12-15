--  Copyright (c) 2026 Kevin J. Rice
with Ricemath_Fanno;
with Ricemath_Isentropic;
with Ricemath_Fanno_Inverse;
with Ricemath_Isentropic_Inverse;

separate (Run_Tests)
procedure Inverses (Object : in out Contracts.Test) is
   pragma Unreferenced (Object);
   use AUnit.Assertions;
   use Ricemath_Fluid_Compressible;
   generic
      type Real is digits <>;
      with package F is new Numerics (Real);
      Path : String;
   package Check_Precision is
      procedure Run;
   end Check_Precision;
   package body Check_Precision is
      package A is new Ricemath_Fanno_Inverse (Real, F);
      package B is new Ricemath_Isentropic_Inverse (Real, F);
      package C is new Ricemath_Fanno (Real, F);
      package D is new Ricemath_Isentropic (Real, F);
      package Replay is new Fixture_Reader.Replays (Real, F);
      type Values is array (Positive range <>) of Real;
      T        : constant Fixture_Reader.Table := Fixture_Reader.Read (Path);
      Active   : Positive := 1;
      type Counts is array (1 .. 8) of Natural;
      Expected : constant Counts :=
        (if Real'Machine_Mantissa = 24
         then [115, 118, 127, 115, 121, 110, 112, 118]
         else [115, 121, 127, 115, 121, 115, 115, 121]);
      Errors   : constant Counts :=
        (if Real'Machine_Mantissa = 24
         then [13, 19, 21, 13, 13, 13, 13, 19]
         else [13, 19, 20, 13, 13, 13, 13, 19]);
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
        (N : Positive; G, V : Real; Branch : Regime) return F.Result
      is (case N is
            when 1      => A.Fanno_Mach_From_Friction_Parameter (G, V, Branch),
            when 2      =>
              A.Fanno_Mach_From_Total_Pressure_Ratio (G, V, Branch),
            when 3      => A.Fanno_Mach_From_Temperature_Ratio (G, V),
            when 4      => A.Fanno_Mach_From_Pressure_Ratio (G, V),
            when 5      => B.Isentropic_Mach_From_Temperature_Ratio (G, V),
            when 6      => B.Isentropic_Mach_From_Pressure_Ratio (G, V),
            when 7      => B.Isentropic_Mach_From_Density_Ratio (G, V),
            when others => B.Isentropic_Mach_From_Area_Ratio (G, V, Branch));
      function Forward (N : Positive; G, M : Real) return F.Result
      is (case N is
            when 1      => C.Fanno_Friction_Parameter (G, M),
            when 2      => C.Fanno_Total_Pressure_Ratio (G, M),
            when 3      => C.Fanno_Temperature_Ratio (G, M),
            when 4      => C.Fanno_Pressure_Ratio (G, M),
            when 5      => D.Isentropic_Temperature_Ratio (G, M),
            when 6      => D.Isentropic_Pressure_Ratio (G, M),
            when 7      => D.Isentropic_Density_Ratio (G, M),
            when others => D.Isentropic_Area_Ratio (G, M));
      function Evaluate (Row : Positive) return F.Result
      is (Inverse
            (Active,
             F.From_F64 (Fixture_Reader.Number (T, Row, "gamma")),
             F.From_F64 (Fixture_Reader.Number (T, Row, "a1")),
             (if Fixture_Reader.Field (T, Row, "branch") = "subsonic"
              then Subsonic
              else Supersonic)));
      procedure Expect_Value (N : Positive; V, Want : Real; B : Regime);
      procedure Expect_Value (N : Positive; V, Want : Real; B : Regime) is
         R : constant F.Result := Inverse (N, F.From_F64 (1.4), V, B);
      begin
         Assert (R.Ok and then R.Value = Want, Name (N) & " endpoint");
      end Expect_Value;
      procedure Expect_Error
        (N : Positive; G, V : Real; B : Regime; Text : String);
      procedure Expect_Error
        (N : Positive; G, V : Real; B : Regime; Text : String)
      is
         R : constant F.Result := Inverse (N, G, V, B);
      begin
         Assert
           (not R.Ok and then Display (R.Failure) = Text, Name (N) & Text);
      end Expect_Error;
      G        : constant Real := F.From_F64 (1.4);
      Missing  : constant String :=
        "no value: no finite Mach number of the branch gives the value";
      Limit    : constant Real :=
        (G + 1.0) / (2.0 * G) * F.Ln ((G + 1.0) / (G - 1.0)) - 1.0 / G;
      procedure Replay_All;
      procedure Replay_All is
      begin
         --  Given fixtures, when replayed, then O, X and errors agree.
         for N in 1 .. 8 loop
            Active := N;
            Replay.Run (T, Name (N), Evaluate'Access);
            declare
               Rows, Bad : Natural := 0;
            begin
               for Row in 1 .. T.Rows loop
                  if Fixture_Reader.Field (T, Row, "function") = Name (N) then
                     Rows := Rows + 1;
                     if Fixture_Reader.Field (T, Row, "error") /= "-" then
                        Bad := Bad + 1;
                     end if;
                  end if;
               end loop;
               Assert (Rows = Expected (N) and Bad = Errors (N), Name (N));
            end;
         end loop;
      end Replay_All;
      procedure Endpoints;
      procedure Endpoints is
      begin
         --  Given sonic values, when either branch is used, then Mach is one.
         for B in Regime loop
            Expect_Value (1, 0.0, 1.0, B);
            Expect_Value (2, 1.0, 1.0, B);
            Expect_Value (8, 1.0, 1.0, B);
            for N in 5 .. 7 loop
               Expect_Value (N, 1.0, 0.0, B);
            end loop;
            --  Given invalid inputs, when checked, then gamma precedes ratio.
            for N in 1 .. 8 loop
               Expect_Error
                 (N,
                  F.NaN,
                  -1.0,
                  B,
                  "invalid input gamma: must be finite and greater than 1");
               Expect_Error
                 (N,
                  G,
                  F.NaN,
                  B,
                  "invalid input "
                  & (if N = 1 then "value" else "ratio")
                  & ": must be finite and at least 0");
               if N = 2 or N >= 5 then
                  Expect_Error
                    (N,
                     G,
                     0.5,
                     B,
                     (if N = 2
                      then Missing
                      else "no value: no Mach number gives a ratio below 1"));
               end if;
            end loop;
         end loop;
         --  Given physical limits, when inverted, then endpoints or errors agree.
         if Real'Machine_Mantissa = 53 then
            Expect_Value (3, (G + 1.0) * 0.5, 0.0, Subsonic);
         end if;
         Expect_Error (1, G, 1.0, Supersonic, Missing);
         Expect_Error (1, G, Limit, Supersonic, Missing);
         Expect_Error (3, G, 0.0, Subsonic, Missing);
         Expect_Error (3, G, F.From_F64 (1.3), Subsonic, Missing);
         Expect_Error (4, G, 0.0, Subsonic, Missing);
      end Endpoints;
      procedure Round_Trips;
      procedure Round_Trips is
      begin
         --  Rust round trips use f64; fixtures above cover both precisions.
         if Real'Machine_Mantissa = 53 then
            --  Given forward ratios, when inverted, then Mach is recovered.
            for G of
              Values'
                [F.From_F64 (1.4), F.From_F64 (1.1), F.From_F64 (5.0 / 3.0)]
            loop
               for M of Values'[F.From_F64 (0.05), 0.5, 1.0, 2.0, 8.0] loop
                  for N in 1 .. 8 loop
                     declare
                        R : constant F.Result :=
                          Inverse
                            (N,
                             G,
                             Forward (N, G, M).Value,
                             (if M < 1.0 then Subsonic else Supersonic));
                     begin
                        Assert
                          (R.Ok and then abs (R.Value - M) <= 1.0E-10 * M,
                           Name (N));
                     end;
                  end loop;
               end loop;
            end loop;
         end if;

      end Round_Trips;
      procedure Run is
      begin
         Replay_All;
         Endpoints;
         Round_Trips;
      end Run;
   end Check_Precision;
   package Narrow is new
     Check_Precision (Float, Float_32, "tests/fixtures/values_f32.tsv");
   package Wide is new
     Check_Precision (Long_Float, Float_64, "tests/fixtures/values.tsv");
begin
   Narrow.Run;
   Wide.Run;
end Inverses;
