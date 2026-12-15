--  Copyright (c) 2026 Kevin J. Rice
with Ricemath_Normal_Shock;
with Ricemath_Normal_Shock_Inverse;
with Ricemath_Isentropic;

separate (Run_Tests)
package body Shocks is
   use AUnit.Assertions;
   use Ricemath_Fluid_Compressible;
   generic
      type Real is digits <>;
      with package F is new Numerics (Real);
      Path : String;
   procedure Check;
   procedure Check is
      package S is new Ricemath_Normal_Shock (Real, F);
      package I is new Ricemath_Normal_Shock_Inverse (Real, F);
      package Iso is new Ricemath_Isentropic (Real, F);
      package Replay is new Fixture_Reader.Replays (Real, F);
      type Fn is access function (G, M : Real) return F.Result;
      Ops                                  : constant array (1 .. 11) of Fn :=
        [S.Normal_Shock_Mach'Access,
         S.Normal_Shock_Pressure_Ratio'Access,
         S.Normal_Shock_Density_Ratio'Access,
         S.Normal_Shock_Temperature_Ratio'Access,
         S.Normal_Shock_Total_Pressure_Ratio'Access,
         S.Normal_Shock_Pitot_Ratio'Access,
         I.Normal_Shock_Mach_From_Downstream_Mach'Access,
         I.Normal_Shock_Mach_From_Pressure_Ratio'Access,
         I.Normal_Shock_Mach_From_Density_Ratio'Access,
         I.Normal_Shock_Mach_From_Temperature_Ratio'Access,
         I.Normal_Shock_Mach_From_Total_Pressure_Ratio'Access];
      function Name (N : Positive) return String
      is ("normal_shock_"
          & (case N is
               when 1      => "mach",
               when 2      => "pressure_ratio",
               when 3      => "density_ratio",
               when 4      => "temperature_ratio",
               when 5      => "total_pressure_ratio",
               when 6      => "pitot_ratio",
               when 7      => "mach_from_downstream_mach",
               when 8      => "mach_from_pressure_ratio",
               when 9      => "mach_from_density_ratio",
               when 10     => "mach_from_temperature_ratio",
               when others => "mach_from_total_pressure_ratio"));
      T                                    : constant Fixture_Reader.Table :=
        Fixture_Reader.Read (Path);
      Active                               : Positive := 1;
      function Evaluate (Row : Positive) return F.Result
      is (Ops (Active)
            (F.From_F64 (Fixture_Reader.Number (T, Row, "gamma")),
             F.From_F64 (Fixture_Reader.Number (T, Row, "a1"))));
      type Values is array (Positive range <>) of Real;
      G, P, Rho, Temp, Total, Pitot, Limit : Real;
   begin
      --  Given fixture rows, when replayed, then values and errors agree.
      for N in Ops'Range loop
         Active := N;
         Replay.Run (T, Name (N), Evaluate'Access);
      end loop;
      for Gamma of
        Values'[F.From_F64 (1.4), F.From_F64 (1.1), F.From_F64 (5.0 / 3.0)]
      loop
         G := Gamma;
         for N in Ops'Range loop
            if N /= 6 then
               Assert
                 (abs (Ops (N) (G, 1.0).Value - 1.0) <= 4.0 * F.Epsilon,
                  "no shock");
            end if;
            Assert
              (Ops (N) (1.0, F.NaN).Failure.Name = "gamma",
               "gamma checked first");
         end loop;
         Assert
           (abs (Ops (6) (G, 1.0).Value
                 / Iso.Isentropic_Pressure_Ratio (G, 1.0).Value
                 - 1.0)
            <= 4.0 * F.Epsilon,
            "sonic pitot");
         for M of Values'[1.001, 1.5, 2.0, 3.0, 5.0, 20.0] loop
            for N in 1 .. 5 loop
               if Real'Machine_Mantissa > 24 then
                  Assert
                    (abs (Ops (N + 6) (G, Ops (N) (G, M).Value).Value - M)
                     <= F.From_F64 (1.0E-10) * M,
                     "round trip");
               end if;
            end loop;
            P := Ops (2) (G, M).Value;
            Rho := Ops (3) (G, M).Value;
            Temp := Ops (4) (G, M).Value;
            Total := Ops (5) (G, M).Value;
            Pitot := Ops (6) (G, M).Value;
            Assert
              (Ops (1) (G, M).Value < 1.0
               and Total < 1.0
               and Rho < (G + 1.0) / (G - 1.0),
               "shock bounds");
            Assert
              (abs (Temp / (P / Rho) - 1.0) <= 16.0 * F.Epsilon, "gas law");
            Assert
              (abs (Pitot
                    / (Total * Iso.Isentropic_Pressure_Ratio (G, M).Value)
                    - 1.0)
               <= 512.0 * F.Epsilon,
               "stagnation identity");
         end loop;
      end loop;
      for M of Values'[1.5, 2.0, 3.0, 5.0] loop
         Limit := F.Exp (F.Ln (M * M) - (M * M - 1.0 / (M * M)) / 2.0);
         Assert
           (abs (Ops (5) (1.0 + F.Epsilon, M).Value / Limit - 1.0)
            < (if Real'Machine_Mantissa > 24
               then F.From_F64 (1.0E-12)
               else F.From_F64 (1.0E-4)),
            "isothermal limit");
      end loop;
   end Check;
   procedure Narrow is new
     Check (Float, Float_32, "tests/fixtures/values_f32.tsv");
   procedure Wide is new
     Check (Long_Float, Float_64, "tests/fixtures/values.tsv");
   procedure Run is
   begin
      Narrow;
      Wide;
   end Run;
end Shocks;
