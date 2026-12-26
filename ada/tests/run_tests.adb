with Ada.Exceptions;
with Fixture_Reader;
with Ada.Command_Line;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Caller;
with AUnit.Test_Suites;
with Ada.Text_IO;
with AUnit.Assertions;
with AUnit.Test_Fixtures;
with Ricemath_Fluid_Compressible;

procedure Run_Tests is
   package Isentropic_Tests is
      procedure Run;
   end Isentropic_Tests;
   package body Isentropic_Tests is separate;
   package Fanno_Tests is
      procedure Run;
   end Fanno_Tests;
   package body Fanno_Tests is separate;
   package Inverses is
      procedure Run;
   end Inverses;
   package body Inverses is separate;
   package Shocks is
      procedure Run;
   end Shocks;
   package body Shocks is separate;
   package Oblique_Tests is
      procedure Run;
   end Oblique_Tests;
   package body Oblique_Tests is separate;
   package Rayleigh_Tests is
      procedure Run;
   end Rayleigh_Tests;
   package body Rayleigh_Tests is separate;
   package Pipe_Flow_Tests is
      procedure Run;
   end Pipe_Flow_Tests;
   package body Pipe_Flow_Tests is separate;
   package Nozzle_Pipeline_Tests is
      procedure Run;
   end Nozzle_Pipeline_Tests;
   package body Nozzle_Pipeline_Tests is separate;
   package Contracts is
      type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
      procedure Version_Matches_Cargo (Object : in out Test);
      procedure Error_Texts (Object : in out Test);
      procedure Constants_And_Results (Object : in out Test);
      procedure Fixture_Contracts (Object : in out Test);
      procedure Isentropic (Object : in out Test);
      procedure Fanno (Object : in out Test);
      procedure Inverse_Relations (Object : in out Test);
      procedure Oblique (Object : in out Test);
      procedure Rayleigh (Object : in out Test);
      procedure Pipe_Flow (Object : in out Test);
      procedure Nozzle_Pipeline (Object : in out Test);
   end Contracts;
   package body Contracts is
      procedure Inverse_Relations (Object : in out Test) is
         pragma Unreferenced (Object);
      begin
         Inverses.Run;
         Shocks.Run;
      end Inverse_Relations;
      procedure Rayleigh (Object : in out Test) is
         pragma Unreferenced (Object);
      begin
         Rayleigh_Tests.Run;
      end Rayleigh;
      procedure Oblique (Object : in out Test) is
         pragma Unreferenced (Object);
      begin
         Oblique_Tests.Run;
      end Oblique;
      procedure Pipe_Flow (Object : in out Test) is
         pragma Unreferenced (Object);
      begin
         Pipe_Flow_Tests.Run;
      end Pipe_Flow;
      procedure Nozzle_Pipeline (Object : in out Test) is
         pragma Unreferenced (Object);
      begin
         Nozzle_Pipeline_Tests.Run;
      end Nozzle_Pipeline;
      procedure Fanno (Object : in out Test) is
         pragma Unreferenced (Object);
      begin
         Fanno_Tests.Run;
      end Fanno;
      procedure Isentropic (Object : in out Test) is
         pragma Unreferenced (Object);
      begin
         Isentropic_Tests.Run;
      end Isentropic;
      use AUnit.Assertions;
      use Ricemath_Fluid_Compressible;
      generic
         type Value_Type is private;
      procedure Check_Equal (Actual, Expected : Value_Type; Message : String);
      procedure Check_Equal (Actual, Expected : Value_Type; Message : String)
      is
      begin
         Assert (Actual = Expected, Message);
      end Check_Equal;
      procedure Check_32 is new Check_Equal (Float);
      procedure Check_64 is new Check_Equal (Long_Float);
      procedure Check_Bits is new Check_Equal (Positive);
      procedure Version_Matches_Cargo (Object : in out Test) is
         pragma Unreferenced (Object);
         File  : Ada.Text_IO.File_Type;
         Found : Boolean := False;
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "Cargo.toml");
         while not Ada.Text_IO.End_Of_File (File) loop
            declare
               Line : constant String := Ada.Text_IO.Get_Line (File);
            begin
               if Line = "version = """ & Version & """" then
                  Found := True;
               end if;
            end;
         end loop;
         Ada.Text_IO.Close (File);
         Assert (Found, "Version equals Cargo.toml package version");
      end Version_Matches_Cargo;
      procedure Error_Texts (Object : in out Test) is
         pragma Unreferenced (Object);
         Invalid     : constant Error := (Invalid_Input, 4, 1, "x", "mach");
         Missing     : constant Error := (No_Value, 0, 1, "r");
         Failed      : constant Error := (No_Convergence, 0, 1, "r");
         Shape       : constant Batch_Error :=
           (Length_Mismatch, 4, "mach", 3, 2);
         Large_Shape : constant Batch_Error :=
           (Length_Mismatch, 0, "", 0, 16#FFFF_FFFF_FFFF_FFFF#);
         Empty       : constant Error := (Invalid_Input, 0, 0, "", "");
      begin
         Assert (Display (Invalid) = "invalid input mach: x", "invalid input");
         Assert (Display (Missing) = "no value: r", "no value");
         Assert (Display (Failed) = "no convergence: r", "no convergence");
         Assert (Display (Shape) = "mach length 2, expected 3", "batch shape");
         Assert
           (Display (Large_Shape) = " length 18446744073709551615, expected 0",
            "batch count bounds");
         Assert (Display (Empty) = "invalid input : ", "empty strings");
         Check_Bits (Regime'Pos (Supersonic), 1, "regimes");
         Check_Bits (Shock_Branch'Pos (Strong), 1, "shock branches");
      end Error_Texts;
      procedure Constants_And_Results (Object : in out Test) is
         pragma Unreferenced (Object);
         package F32 renames Ricemath_Fluid_Compressible.Float_32;
         package F64 renames Ricemath_Fluid_Compressible.Float_64;
         Good : constant F32.Result := (True, No_Value, 0, 0, 1.0);
         Bad  : constant F64.Result :=
           (False, No_Value, 0, 1, (No_Value, 0, 1, "r"));
      begin
         Check_32 (F32.Zero, 0.0, "f32 zero");
         Check_64 (F64.Zero, 0.0, "f64 zero");
         Check_32 (F32.One, 1.0, "f32 one");
         Check_64 (F64.One, 1.0, "f64 one");
         Check_32 (F32.Two, 2.0, "f32 two");
         Check_64 (F64.Two, 2.0, "f64 two");
         Check_32 (F32.Half, 0.5, "f32 half");
         Check_64 (F64.Half, 0.5, "f64 half");
         Check_64 (F32.Pi_64, 16#3.243F6A8885A30#, "f32 source pi");
         Check_64 (F64.Pi_64, 16#3.243F6A8885A30#, "f64 source pi");
         Check_64 (F32.Half_Pi_64, 16#1.921FB54442D18#, "f32 source half pi");
         Check_64 (F64.Half_Pi_64, 16#1.921FB54442D18#, "f64 source half pi");
         Check_32 (F32.Pi, 16#3.243F6C#, "f32 pi bits");
         Check_64 (F64.Pi, 16#3.243F6A8885A30#, "f64 pi bits");
         Check_32 (F32.Frac_Pi_2, 16#1.921FB6#E+0, "f32 half pi bits");
         Check_64 (F64.Frac_Pi_2, 16#1.921FB54442D18#E+0, "f64 half pi bits");
         Check_32 (F32.Epsilon, 2.0**(-23), "f32 epsilon");
         Check_64 (F64.Epsilon, 2.0**(-52), "f64 epsilon");
         Check_32 (F32.Max, 16#F.FFFFF#E+31, "f32 max");
         Check_64 (F64.Max, 16#F.FFFFFFFFFFFF8#E+255, "f64 max");
         Check_32 (F32.Min_Positive, 2.0**(-126), "f32 min normal");
         Check_64 (F64.Min_Positive, 2.0**(-1022), "f64 min normal");
         Check_Bits (F32.Mantissa_Digits, 24, "f32 mantissa bits");
         Check_Bits (F64.Mantissa_Digits, 53, "f64 mantissa bits");
         Assert (F32.NaN /= F32.NaN and F64.NaN /= F64.NaN, "quiet NaNs");
         Assert (Good.Ok and then Good.Value = 1.0, "success value");
         Assert
           (not Bad.Ok and then Display (Bad.Failure) = "no value: r",
            "failure value");
      end Constants_And_Results;
      generic
         type Real is digits <>;
         Path : String;
         Count : Positive;
      procedure Check_Fixtures;
      procedure Check_Fixtures is
         package F is new Numerics (Real);
         package R is new Fixture_Reader.Replays (Real, F);
         T      : Fixture_Reader.Table := Fixture_Reader.Read (Path);
         Broken : Boolean := False;
         function Evaluate (Row : Positive) return F.Result;
         function Evaluate (Row : Positive) return F.Result is
            Y : constant Real :=
              (if Broken
               then F.NaN
               else F.From_F64 (Fixture_Reader.Number (T, Row, "o")));
         begin
            return (True, No_Value, 0, 0, Y);
         end Evaluate;
      begin
         Assert (T.Rows = Count, "Go reader row count");
         T.Rows := 4;
         R.Run (T, "isentropic_temperature_ratio", Evaluate'Access);
         Assert
           (F.Sqrt (9.0) = 3.0
            and F.Exp (0.0) = 1.0
            and F.Ln (1.0) = 0.0
            and F.Sin (0.0) = 0.0
            and F.Cos (0.0) = 1.0
            and F.Tan (0.0) = 0.0
            and F.Asin (0.0) = 0.0
            and F.Atan (0.0) = 0.0
            and F.Atan2 (-0.0, -1.0) = -F.Pi,
            "elementary helpers");
         Assert
           (abs (F.Exp_M1 (F.Epsilon) - F.Epsilon) <= 4.0 * F.Epsilon**2
            and abs (F.Ln_1p (F.Epsilon) - F.Epsilon) <= 4.0 * F.Epsilon**2,
            "small arguments");
         Assert
           (F.Minimum (F.NaN, 2.0) = 2.0
            and F.Maximum (F.NaN, 2.0) = 2.0
            and F.Is_NaN (F.Sqrt (-1.0))
            and not F.Is_Finite (F.Exp (F.Max))
            and F.To_F64 (F.Abs_Value (-0.5)) = 0.5,
            "IEEE helpers");
         Broken := True;
         R.Run (T, "isentropic_temperature_ratio", Evaluate'Access);
         Assert (False, "NaN must fail replay");
      exception
         when Fixture_Reader.Fixture_Error =>
            Assert (Broken, "only broken replay may fail");
      end Check_Fixtures;
      procedure Fixture_Contracts (Object : in out Test) is
         pragma Unreferenced (Object);
         procedure Narrow is new
           Check_Fixtures (Float, "tests/fixtures/values_f32.tsv", 6609);
         procedure Wide is new
           Check_Fixtures (Long_Float, "tests/fixtures/values.tsv", 6653);
         T : Fixture_Reader.Table;
      begin
         Narrow;
         Wide;
         T.Columns.Append ("bad");
         T.Cells.Append ("bad");
         T.Lines.Append (" 4");
         declare
            Unused : constant Long_Float :=
              Fixture_Reader.Number (T, 1, "bad");
         begin
            Assert (False, "bad number must fail");
         end;
      exception
         when E : Fixture_Reader.Fixture_Error =>
            Assert
              (Ada.Exceptions.Exception_Message (E)
               = "fixture line 4: bad number in bad",
               "line diagnostic");
      end Fixture_Contracts;
   end Contracts;
   package Caller is new AUnit.Test_Caller (Contracts.Test);
   function Suite return AUnit.Test_Suites.Access_Test_Suite;
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Tests : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Tests.Add_Test
        (Caller.Create
           ("Version matches Cargo", Contracts.Version_Matches_Cargo'Access));
      Tests.Add_Test
        (Caller.Create ("Rust error texts", Contracts.Error_Texts'Access));
      Tests.Add_Test
        (Caller.Create
           ("Both float contracts", Contracts.Constants_And_Results'Access));
      Tests.Add_Test
        (Caller.Create
           ("Fixture contracts", Contracts.Fixture_Contracts'Access));
      Tests.Add_Test
        (Caller.Create
           ("Isentropic replay and properties", Contracts.Isentropic'Access));
      Tests.Add_Test
        (Caller.Create
           ("Fanno replay and properties", Contracts.Fanno'Access));
      Tests.Add_Test
        (Caller.Create
           ("Inverse replay and properties",
            Contracts.Inverse_Relations'Access));
      Tests.Add_Test
        (Caller.Create
           ("Oblique replay and properties", Contracts.Oblique'Access));
      Tests.Add_Test
        (Caller.Create
           ("Rayleigh replay and properties", Contracts.Rayleigh'Access));
      Tests.Add_Test
        (Caller.Create
           ("Pipe flow replay and properties", Contracts.Pipe_Flow'Access));
      Tests.Add_Test
        (Caller.Create
           ("Nozzle, pipeline and compression replay",
            Contracts.Nozzle_Pipeline'Access));
      return Tests;
   end Suite;
   function Run is new AUnit.Run.Test_Runner_With_Status (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
   use type AUnit.Status;
begin
   if Run (Reporter) /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Run_Tests;
