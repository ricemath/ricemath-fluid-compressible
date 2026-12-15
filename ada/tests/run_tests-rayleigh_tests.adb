--  Copyright (c) 2026 Kevin J. Rice
with Ada.Unchecked_Conversion;
with Interfaces;
with Ricemath_Rayleigh;
with Ricemath_Rayleigh_Inverse;

separate (Run_Tests)
package body Rayleigh_Tests is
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
      package A is new Ricemath_Rayleigh (Real, F);
      package B is new Ricemath_Rayleigh_Inverse (Real, F);
      package Replay is new Fixture_Reader.Replays (Real, F);
      T      : constant Fixture_Reader.Table := Fixture_Reader.Read (Path);
      Active : Positive := 1;
      type Values is array (Positive range <>) of Real;
      function Name (N : Positive) return String
      is ("rayleigh_"
          & (case N is
               when 1      => "pressure_ratio",
               when 2      => "temperature_ratio",
               when 3      => "density_ratio",
               when 4      => "velocity_ratio",
               when 5      => "total_temperature_ratio",
               when 6      => "total_pressure_ratio",
               when 7      => "mach_from_total_temperature_ratio",
               when 8      => "mach_from_total_pressure_ratio",
               when others => "mach_from_pressure_ratio"));
      function Call
        (N : Positive; G, V : Real; Branch : Regime) return F.Result
      is (case N is
            when 1      => A.Rayleigh_Pressure_Ratio (G, V),
            when 2      => A.Rayleigh_Temperature_Ratio (G, V),
            when 3      => A.Rayleigh_Density_Ratio (G, V),
            when 4      => A.Rayleigh_Velocity_Ratio (G, V),
            when 5      => A.Rayleigh_Total_Temperature_Ratio (G, V),
            when 6      => A.Rayleigh_Total_Pressure_Ratio (G, V),
            when 7      =>
              B.Rayleigh_Mach_From_Total_Temperature_Ratio (G, V, Branch),
            when 8      =>
              B.Rayleigh_Mach_From_Total_Pressure_Ratio (G, V, Branch),
            when others => B.Rayleigh_Mach_From_Pressure_Ratio (G, V));
      function Evaluate (Row : Positive) return F.Result
      is (Call
            (Active,
             F.From_F64 (Fixture_Reader.Number (T, Row, "gamma")),
             F.From_F64 (Fixture_Reader.Number (T, Row, "a1")),
             (if Active in 7 | 8
                and then Fixture_Reader.Field (T, Row, "branch") = "supersonic"
              then Supersonic
              else Subsonic)));
      function Dd_Close (X : B.DD; Expected : Real) return Boolean
      is (abs ((X.Hi - Expected) + X.Lo) < 1.0E-12 * Expected);
      procedure Near (Y : F.Result; M : Real; Text : String);
      procedure Near (Y : F.Result; M : Real; Text : String) is
      begin
         Assert (Y.Ok and then abs (Y.Value - M) <= 1.0E-6 * M, Text);
      end Near;
      procedure Run is
         G  : constant Real := F.From_F64 (1.4);
         Gs : constant Real := F.From_F64 (3.0);
      begin
         --  Given fixture rows, when replayed, then values and errors agree.
         for N in 1 .. 9 loop
            Active := N;
            Replay.Run (T, Name (N), Evaluate'Access);
         end loop;
         --  Given sonic Mach, when the ratios are computed, then each is one.
         for N in 1 .. 6 loop
            declare
               Y : constant F.Result := Call (N, G, 1.0, Subsonic);
            begin
               Assert (Y.Ok, "sonic ok");
               Assert (abs (Y.Value - 1.0) <= 4.0 * F.Epsilon, "sonic one");
            end;
         end loop;
         --  Given Mach zero, then the ratios have their limits.
         Assert (A.Rayleigh_Temperature_Ratio (G, 0.0).Value = 0.0, "T zero");
         Assert (A.Rayleigh_Velocity_Ratio (G, 0.0).Value = 0.0, "V zero");
         Assert (not A.Rayleigh_Density_Ratio (G, 0.0).Ok, "rho at zero");
         --  Given a bad gamma and a bad Mach, then gamma is reported first.
         Assert
           (Display (A.Rayleigh_Pressure_Ratio (1.0, -1.0).Failure)
            = "invalid input gamma: must be finite and greater than 1",
            "gamma first");
         Assert
           (Display (A.Rayleigh_Pressure_Ratio (G, -1.0).Failure)
            = "invalid input mach: must be finite and at least 0",
            "mach second");
         --  Given endpoints, when inverted, then one and zero come back.
         for Rg in Regime loop
            Assert
              (B.Rayleigh_Mach_From_Total_Temperature_Ratio (G, 1.0, Rg).Value
               = 1.0,
               "T0 one");
            Assert
              (B.Rayleigh_Mach_From_Total_Pressure_Ratio (G, 1.0, Rg).Value
               = 1.0,
               "p0 one");
         end loop;
         Assert
           (B.Rayleigh_Mach_From_Total_Temperature_Ratio (G, 0.0, Subsonic)
              .Value
            = 0.0,
            "T0 zero");
         --  Given unattainable ratios, then No_Value comes back.
         Assert
           (B.Rayleigh_Mach_From_Total_Temperature_Ratio (G, 1.5, Subsonic)
              .Kind
            = No_Value
            and then not B.Rayleigh_Mach_From_Pressure_Ratio (G, 0.0).Ok
            and then not B.Rayleigh_Mach_From_Pressure_Ratio (G, 2.5).Ok
            and then not B.Rayleigh_Mach_From_Total_Pressure_Ratio
                           (G, 0.5, Supersonic)
                           .Ok,
            "unattainable");
         --  Given Mach values, when inverted, then Mach is recovered.
         if Real'Machine_Mantissa = 53 then
            for M of Values'[0.05, 0.5, 0.9, 2.0, 5.0] loop
               declare
                  Rg      : constant Regime :=
                    (if M < 1.0 then Subsonic else Supersonic);
                  Total_T : constant F.Result :=
                    A.Rayleigh_Total_Temperature_Ratio (G, M);
                  Total_P : constant F.Result :=
                    A.Rayleigh_Total_Pressure_Ratio (G, M);
                  Static  : constant F.Result :=
                    A.Rayleigh_Pressure_Ratio (G, M);
               begin
                  Near
                    (B.Rayleigh_Mach_From_Total_Temperature_Ratio
                       (G, Total_T.Value, Rg),
                     M,
                     Name (7));
                  Near
                    (B.Rayleigh_Mach_From_Total_Pressure_Ratio
                       (G, Total_P.Value, Rg),
                     M,
                     Name (8));
                  Near
                    (B.Rayleigh_Mach_From_Pressure_Ratio (G, Static.Value),
                     M,
                     Name (9));
               end;
            end loop;
         end if;
         --  Given double-double values, when combined, then parts are kept.
         declare
            P     : constant B.DD :=
              B.DD_Mul (B.DD_Exp ((0.5, 0.0)), B.DD_Exp ((-0.5, 0.0)));
            X     : Real := 0.0;
            Third : constant B.DD := B.DD_Div ((1.0, 0.0), (3.0, 0.0));
         begin
            Assert (Dd_Close (P, 1.0), "exp reciprocals");
            for V of Values'[0.0, 0.5, 1.0, 3.0, 15.0, 1023.0] loop
               X := V;
               Assert
                 (Dd_Close (B.DD_Exp (B.DD_Ln1p ((X, 0.0))), 1.0 + X),
                  "exp ln1p");
            end loop;
            Assert
              (Dd_Close (B.DD_Exp (B.DD_Artanh_Series (Third)), 2.0),
               "artanh ln2");
         end;
         --  Given gamma 3, the Mach zero limit is sqrt 2: sides are exact.
         Assert (not B.Ratio_Above_Mach0_Total_Pressure (Gs, F.One), "low");
         Assert (B.Ratio_Above_Mach0_Total_Pressure (Gs, F.Two), "high");
      end Run;
   end Check_Precision;
   package Narrow is new
     Check_Precision (Float, Float_32, "tests/fixtures/values_f32.tsv");
   package Wide is new
     Check_Precision (Long_Float, Float_64, "tests/fixtures/values.tsv");
   function Bits64 is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);
   function Bits32 is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_32, Float);
   procedure Run is
      type Ints is array (Positive range <>) of Integer;
      package W is new Ricemath_Rayleigh_Inverse (Long_Float, Float_64);
      package N is new Ricemath_Rayleigh_Inverse (Float, Float_32);
      Lower64 : constant Long_Float := Bits64 (16#3FF6_A09E_667F_3BCC#);
      Upper64 : constant Long_Float := Bits64 (16#3FF6_A09E_667F_3BCD#);
      Lower32 : constant Float := Bits32 (16#3FB5_04F3#);
      Upper32 : constant Float := Bits32 (16#3FB5_04F4#);
      Tiny    : constant Long_Float := 2.0**(-54);
      Split   : constant Long_Float := 1.0 + 2.0**(-27);
      Exact64 : constant Long_Float := 1.0 + 2.0**(-26);
      Split32 : constant Float := 1.0 + 2.0**(-13);
   begin
      Narrow.Run;
      Wide.Run;
      --  Given the split product of 1 + 2^-27, then the residual is exact.
      for E of Ints'[0, 100, -100] loop
         declare
            P : constant W.DD :=
              W.Two_Prod (Split * 2.0**E, Split * 2.0**(-E));
         begin
            Assert (P.Hi = Exact64 and then P.Lo = Tiny, "f64 split product");
         end;
      end loop;
      for E of Ints'[0, 20, -20] loop
         declare
            P : constant N.DD :=
              N.Two_Prod (Split32 * 2.0**E, Split32 * 2.0**(-E));
         begin
            Assert
              (P.Hi = 1.0 + 2.0**(-12) and then P.Lo = 2.0**(-26),
               "f32 split product");
         end;
      end loop;
      --  Given tiny low parts, then both cross terms are kept.
      declare
         P : constant W.DD := W.DD_Mul ((1.0, Tiny), (1.0, Tiny * 2.0));
      begin
         Assert (P.Hi = 1.0 + Tiny * 4.0 and then P.Lo = -Tiny, "cross");
      end;
      --  Given floats next to sqrt 2, then the limit has an exact side.
      Assert (not W.Ratio_Above_Mach0_Total_Pressure (3.0, Lower64), "l64");
      Assert (W.Ratio_Above_Mach0_Total_Pressure (3.0, Upper64), "u64");
      Assert (not N.Ratio_Above_Mach0_Total_Pressure (3.0, Lower32), "l32");
      Assert (N.Ratio_Above_Mach0_Total_Pressure (3.0, Upper32), "u32");
      --  Given exact dyadic limits, then equal is not above, next is above.
      declare
         Gamma : constant array (1 .. 2) of Long_Float := [0.0, 0.75];
         Exact : constant array (1 .. 2) of Long_Float :=
           [1.0, 2401.0 / 2048.0];
      begin
         for I in 1 .. 2 loop
            declare
               Next : constant Long_Float := Long_Float'Succ (Exact (I));
            begin
               Assert
                 (not W.Ratio_Above_Mach0_Total_Pressure (Gamma (I), Exact (I))
                  and then W.Ratio_Above_Mach0_Total_Pressure
                             (Gamma (I), Next),
                  "dyadic limit");
            end;
         end loop;
      end;
   end Run;
end Rayleigh_Tests;
