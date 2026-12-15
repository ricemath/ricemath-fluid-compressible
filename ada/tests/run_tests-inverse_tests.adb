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
   generic
      type Real is digits <>;
      with package F is new Numerics (Real);
      Path : String;
   procedure Check_Precision;
   procedure Check_Precision is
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
            for M of Values'[F.From_F64 (0.05), 0.5, 1.0, 2.0, 8.0] loop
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
                     Assert (abs (R.Value - M) <= Bound (G, M), Name (N));
                  end;
               end loop;
            end loop;
         end loop;
      end Round_Trips;
   begin
      --  Given fixtures, when replayed, then O, X and errors agree.
      for N in 1 .. 8 loop
         Active := N;
         Replay.Run (T, Name (N), Evaluate'Access);
      end loop;
      Round_Trips;
   end Check_Precision;
   procedure Narrow is new
     Check_Precision (Float, Float_32, "tests/fixtures/values_f32.tsv");
   procedure Wide is new
     Check_Precision (Long_Float, Float_64, "tests/fixtures/values.tsv");
   procedure Run is
   begin
      Narrow;
      Wide;
   end Run;
end Inverse_Tests;
