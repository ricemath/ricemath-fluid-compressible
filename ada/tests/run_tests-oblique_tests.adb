--  Copyright (c) 2026 Kevin J. Rice
with Ricemath_Oblique;

separate (Run_Tests)
package body Oblique_Tests is
   use AUnit.Assertions;
   use Ricemath_Fluid_Compressible;
   generic
      type Real is digits <>;
      with package F is new Numerics (Real);
      Path : String;
   package Check is
      procedure Run;
   end Check;
   package body Check is
      package O is new Ricemath_Oblique (Real, F);
      package Replay is new Fixture_Reader.Replays (Real, F);
      T      : constant Fixture_Reader.Table := Fixture_Reader.Read (Path);
      Active : Positive := 1;
      function Name (N : Positive) return String
      is ("oblique_shock_"
          & (case N is
               when 1      => "deflection",
               when 2      => "downstream_mach",
               when 3      => "max_deflection",
               when 4      => "max_deflection_wave_angle",
               when 5      => "sonic_wave_angle",
               when others => "sonic_deflection"));
      function Call (N : Positive; G, M, B : Real) return F.Result
      is (case N is
            when 1      => O.Oblique_Shock_Deflection (G, M, B),
            when 2      => O.Oblique_Shock_Downstream_Mach (G, M, B),
            when 3      => O.Oblique_Shock_Max_Deflection (G, M),
            when 4      => O.Oblique_Shock_Max_Deflection_Wave_Angle (G, M),
            when 5      => O.Oblique_Shock_Sonic_Wave_Angle (G, M),
            when others => O.Oblique_Shock_Sonic_Deflection (G, M));
      function Evaluate (Row : Positive) return F.Result
      is (Call
            (Active,
             F.From_F64 (Fixture_Reader.Number (T, Row, "gamma")),
             F.From_F64 (Fixture_Reader.Number (T, Row, "a1")),
             (if Active <= 2
              then F.From_F64 (Fixture_Reader.Number (T, Row, "a2"))
              else 0.0)));
      type Values is array (Positive range <>) of Real;
      procedure Run is
         Bm, Tm, Bs, Ts, Down : Real;
         Count, Errors        : Natural;
      begin
         --  Given each fixture row, when replayed, then its bound/error holds.
         for N in 1 .. 6 loop
            Active := N;
            Count := 0;
            Errors := 0;
            for Row in 1 .. T.Rows loop
               if Fixture_Reader.Field (T, Row, "function") = Name (N) then
                  Count := Count + 1;
                  if Fixture_Reader.Field (T, Row, "error") /= "-" then
                     Errors := Errors + 1;
                  end if;
               end if;
            end loop;
            Assert
              (Count = (if N <= 2 then 397 else 68)
               and Errors = (if N <= 2 then 61 else 8),
               "fixture coverage");
            Replay.Run (T, Name (N), Evaluate'Access);
            Assert
              (Call (N, 1.0, F.NaN, F.NaN).Failure.Name = "gamma",
               "gamma first");
            Assert
              (Call (N, 1.4, 0.0, F.NaN).Failure.Name = "mach", "mach second");
         end loop;
         --  Given sonic input, when evaluated, then turning is zero.
         for G of Values'[F.From_F64 (1.4), F.From_F64 (5.0 / 3.0)] loop
            for N in 3 .. 6 loop
               Assert
                 (abs (Call (N, G, 1.0, 0.0).Value
                       - (if N = 4 or N = 5 then F.Frac_Pi_2 else 0.0))
                  <= 4.0 * F.Epsilon,
                  "sonic limit");
            end loop;
            --  Given critical points, when checked, then sonic and peak agree.
            for M of Values'[1.2, 2.0, 5.0, 10.0] loop
               Bm := Call (4, G, M, 0.0).Value;
               Tm := Call (3, G, M, 0.0).Value;
               Bs := Call (5, G, M, 0.0).Value;
               Ts := Call (6, G, M, 0.0).Value;
               Down := Call (2, G, M, Bs).Value;
               Assert
                 (abs (Call (1, G, M, Bm).Value - Tm)
                  <= 64.0 * F.Epsilon * abs Tm,
                  "peak relation");
               Assert (Bs < Bm and Ts < Tm, "critical order");
               Assert (abs (Down - 1.0) <= 64.0 * F.Epsilon, "sonic Mach");
            end loop;
         end loop;
         --  Given wave inputs, when checked, then domains and shock agree.
         for N in 1 .. 2 loop
            Assert
              (not Call (N, 1.4, 2.0, F.Asin (0.5) / 2.0).Ok
               and then Call (N, 1.4, 2.0, F.Asin (0.5) / 2.0).Kind = No_Value,
               "below Mach angle");
            Assert (Call (N, 1.4, 2.0, 2.0).Failure.Name = "beta", "beta");
         end loop;
         Assert
           (Call (1, 1.4, 2.0, 1.0).Value > 0.0
            and Call (2, 1.4, 2.0, 1.0).Value < 2.0,
            "attached shock");
      end Run;
   end Check;
   package Narrow is new
     Check (Float, Float_32, "tests/fixtures/values_f32.tsv");
   package Wide is new
     Check (Long_Float, Float_64, "tests/fixtures/values.tsv");
   procedure Run is
   begin
      Narrow.Run;
      Wide.Run;
   end Run;
end Oblique_Tests;
