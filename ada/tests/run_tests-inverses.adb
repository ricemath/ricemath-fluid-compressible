--  Copyright (c) 2026 Kevin J. Rice
with Ricemath_Fanno;
with Ricemath_Isentropic;
with Ricemath_Fanno_Inverse;
with Ricemath_Isentropic_Inverse;

separate (Run_Tests)
package body Inverses is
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
      T      : constant Fixture_Reader.Table := Fixture_Reader.Read (Path);
      Active : Positive := 1;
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
      procedure Replay_All;
      procedure Replay_All is
      begin
         --  Given fixtures, when replayed, then O, X and errors agree.
         for N in 1 .. 8 loop
            Active := N;
            Replay.Run (T, Name (N), Evaluate'Access);
         end loop;
      end Replay_All;
      procedure Endpoints;
      procedure Endpoints is
         G : constant Real := F.From_F64 (1.4);
         procedure Good (R : F.Result; Want : Real);
         procedure Good (R : F.Result; Want : Real) is
         begin
            Assert (R.Ok and then R.Value = Want, "inverse endpoint");
         end Good;
         procedure Bad (R : F.Result);
         procedure Bad (R : F.Result) is
         begin
            Assert (not R.Ok and then R.Kind = No_Value, "physical range");
         end Bad;
      begin
         --  Given endpoints and invalid ranges, when inverted, then agree.
         for Branch in Regime loop
            Good (Inverse (1, G, 0.0, Branch), 1.0);
            Good (Inverse (2, G, 1.0, Branch), 1.0);
            Good (Inverse (8, G, 1.0, Branch), 1.0);
            for N in 5 .. 8 loop
               Bad (Inverse (N, G, 0.5, Branch));
            end loop;
            Bad (Inverse (2, G, 0.5, Branch));
         end loop;
         Good (Inverse (5, G, 1.0, Subsonic), 0.0);
         if Real'Machine_Mantissa = 53 then
            Good (Inverse (3, G, (G + 1.0) * 0.5, Subsonic), 0.0);
         end if;
         Bad (Inverse (1, G, 1.0, Supersonic));
         Bad
           (Inverse
              (1,
               G,
               (G + 1.0) / (2.0 * G) * F.Ln ((G + 1.0) / (G - 1.0)) - 1.0 / G,
               Supersonic));
         Bad (Inverse (3, G, 0.0, Subsonic));
         Bad (Inverse (3, G, F.From_F64 (1.3), Subsonic));
         Bad (Inverse (4, G, 0.0, Subsonic));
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
   procedure Run is
   begin
      Narrow.Run;
      Wide.Run;
   end Run;
end Inverses;
