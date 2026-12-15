with Ada.Command_Line;
with Ada.Exceptions;
with Fixture_Reader;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Caller;
with AUnit.Test_Suites;
with Ada.Text_IO;
with AUnit.Assertions;
with AUnit.Test_Fixtures;
with Ricemath_Fluid_Compressible;

procedure Run_Tests is
   package Contracts is
      type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
      procedure Version_Matches_Cargo (Object : in out Test);
      procedure Error_Texts (Object : in out Test);
      procedure Constants_And_Results (Object : in out Test);
      procedure Replay_Contracts (Object : in out Test);
      procedure Float_Helpers (Object : in out Test);
      procedure Fixture_Row_Counts (Object : in out Test);
      procedure Fixture_Bad_Row (Object : in out Test);
   end Contracts;
   package body Contracts is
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
      procedure Float_Helpers (Object : in out Test) is
         pragma Unreferenced (Object);
         generic
            type Real is digits <>;
         procedure Check_Helpers;
         procedure Check_Helpers is
            package F is new Numerics (Real);
            procedure Near (Actual, Expected : Real);
            procedure Near (Actual, Expected : Real) is
            begin
               Assert
                 (abs (Actual - Expected) <= 8.0 * F.Epsilon * abs Expected,
                  "helper tolerance");
            end Near;
         begin
            Near (F.Sqrt (9.0), 3.0);
            Near (F.Exp_M1 (0.0), 0.0);
            Near (F.Abs_Value (-2.0), 2.0);
            Assert
              (F.Is_NaN (F.Minimum (2.0, F.NaN))
               and F.Is_NaN (F.Maximum (2.0, F.NaN)),
               "NaN order");
            Near (F.From_F64 (Long_Float (F.Max)), F.Max);
            Near (F.Exp (0.0), 1.0);
            Near (F.Ln (1.0), 0.0);
            Near (F.Exp_M1 (F.Epsilon), F.Epsilon);
            Near (F.Ln_1p (F.Epsilon), F.Epsilon);
            Near (F.Exp_M1 (-F.Epsilon), -F.Epsilon);
            Near (F.Ln_1p (-F.Epsilon), -F.Epsilon);
            Near (F.Sin (0.0), 0.0);
            Near (F.Cos (0.0), 1.0);
            Near (F.Tan (0.0), 0.0);
            Near (F.Asin (0.0), 0.0);
            Near (F.Atan (0.0), 0.0);
            Near (F.Atan2 (1.0, 0.0), F.Frac_Pi_2);
            Near (F.Atan2 (0.0, 1.0), 0.0);
            Near (F.Atan2 (-0.0, -1.0), -F.Pi);
            Assert
              (Real'Copy_Sign (1.0, F.Abs_Value (-0.0)) = 1.0,
               "abs clears zero sign");
            Near (F.Abs_Value (-2.5), 2.5);
            Near (F.From_F64 (0.5), 0.5);
            Assert (F.To_F64 (0.5) = 0.5, "exact widening");
            Near (F.Minimum (F.NaN, 2.0), 2.0);
            Near (F.Maximum (F.NaN, 2.0), 2.0);
            Assert (F.Is_NaN (F.Sqrt (-1.0)), "sqrt domain");
            Assert (F.Is_NaN (F.Ln (-1.0)), "log domain");
            Assert (F.Is_NaN (F.Asin (2.0)), "asin domain");
            Assert (not F.Is_Finite (F.Ln (0.0)), "log zero");
            Assert (not F.Is_Finite (F.Exp (F.Max)), "exp overflow");
            Assert (F.Is_Finite (F.Max), "largest finite");
         end Check_Helpers;
         procedure Check_32_Helpers is new Check_Helpers (Float);
         procedure Check_64_Helpers is new Check_Helpers (Long_Float);
      begin
         Check_32_Helpers;
         Check_64_Helpers;
         Check_32
           (Float_32.From_F64 (Long_Float (Float'Last) * (1.0 + 2.0**(-25))),
            Float'Last,
            "conversion rounding");
         Assert
           (not Float_32.Is_Finite (Float_32.From_F64 (Long_Float'Last)),
            "conversion overflow");
      end Float_Helpers;
      generic
         type Real is digits <>;
         Path : String;
      package Replay_Checks is
         procedure Run;
      end Replay_Checks;
      package body Replay_Checks is
         package F is new Numerics (Real);
         package R is new Fixture_Reader.Replays (Real, F);
         Item : constant Fixture_Reader.Table := Fixture_Reader.Read (Path);
         Mode : Natural := 0;
         Seen : Natural := 0;
         function Evaluate
           (Branch : String; Args : R.Arguments) return F.Result;
         procedure Reject (Name : String);
         function Evaluate
           (Branch : String; Args : R.Arguments) return F.Result
         is
            pragma Unreferenced (Branch, Args);
            Row : Positive := 1;
         begin
            Seen := Seen + 1;
            for Index in 1 .. Item.Rows loop
               if Fixture_Reader.Field (Item, Index, 1)
                 = "isentropic_temperature_ratio"
               then
                  if Row = Seen then
                     Row := Index;
                     exit;
                  end if;
                  Row := Row + 1;
               end if;
            end loop;
            if Mode = 1 then
               return (True, No_Value, 0, 0, F.NaN);
            elsif Mode = 2 then
               return
                 (False, No_Convergence, 0, 0, (No_Convergence, 0, 0, ""));
            end if;
            declare
               Error : constant String :=
                 Fixture_Reader.Field
                   (Item, Row, Fixture_Reader.Col (Item, "error"));
            begin
               if Error = "NoValue" then
                  return (False, No_Value, 0, 0, (No_Value, 0, 0, ""));
               elsif Error /= "-" then
                  declare
                     Name : constant String := Error (14 .. Error'Last);
                  begin
                     return
                       (False,
                        Invalid_Input,
                        Name'Length,
                        0,
                        (Invalid_Input, Name'Length, 0, "", Name));
                  end;
               end if;
            end;
            return
              (True,
               No_Value,
               0,
               0,
               F.From_F64 (Fixture_Reader.Number (Item, Row, "o")));
         end Evaluate;
         procedure Reject (Name : String) is
         begin
            Seen := 0;
            declare
               Unused : constant R.Report :=
                 R.Run (Item, Name, Evaluate'Access);
            begin
               Assert (False, "bad replay accepted");
            end;
         exception
            when Fixture_Reader.Fixture_Error =>
               null;
         end Reject;
         procedure Run is
            Report : constant R.Report :=
              R.Run (Item, "isentropic_temperature_ratio", Evaluate'Access);
         begin
            Assert
              (Report.Rows > Report.Error_Rows
               and Report.Error_Rows > 0
               and Report.X_Rows > 0
               and Report.Mono_Steps > 0,
               "replay covers O, X, P and errors");
            Mode := 1;
            Reject ("isentropic_temperature_ratio");
            Reject ("absent");
            Mode := 2;
            Reject ("isentropic_temperature_ratio");
         end Run;
      end Replay_Checks;
      procedure Replay_Contracts (Object : in out Test) is
         pragma Unreferenced (Object);
         package Replay_32 is new
           Replay_Checks (Float, "tests/fixtures/values_f32.tsv");
         package Replay_64 is new
           Replay_Checks (Long_Float, "tests/fixtures/values.tsv");
      begin
         Replay_32.Run;
         Replay_64.Run;
         Assert
           (Fixture_Reader.Num ("nan") /= Fixture_Reader.Num ("nan"),
            "NaN parsing");
         Assert
           (Fixture_Reader.Num ("inf") > Long_Float'Last
            and Fixture_Reader.Num ("-inf") < -Long_Float'Last,
            "infinity parsing");
         begin
            declare
               Unused : constant Long_Float := Fixture_Reader.Num ("bad");
            begin
               Assert (False, "invalid number accepted");
            end;
         exception
            when Fixture_Reader.Fixture_Error =>
               null;
         end;
      end Replay_Contracts;
      procedure Fixture_Row_Counts (Object : in out Test) is
         pragma Unreferenced (Object);
         --  Counts equal those of the Go reader (data rows, no header).
         Wide   : constant Fixture_Reader.Table :=
           Fixture_Reader.Read ("tests/fixtures/values.tsv");
         Narrow : constant Fixture_Reader.Table :=
           Fixture_Reader.Read ("tests/fixtures/values_f32.tsv");
      begin
         Check_Bits (Wide.Rows, 6653, "values.tsv rows");
         Check_Bits (Narrow.Rows, 6609, "values_f32.tsv rows");
         Check_Bits (Fixture_Reader.Col (Wide, "function"), 1, "first column");
         Check_Bits (Fixture_Reader.Col (Wide, "mono"), 12, "last column");
         Assert (Fixture_Reader.Col (Wide, "absent") = 0, "absent column");
         Assert
           (Fixture_Reader.Field (Wide, 1, 1) = "isentropic_temperature_ratio",
            "first field");
      end Fixture_Row_Counts;
      procedure Fixture_Bad_Row (Object : in out Test) is
         pragma Unreferenced (Object);
         Path : constant String := "target/ada/bad_fixture.tsv";
         File : Ada.Text_IO.File_Type;
      begin
         Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, Path);
         Ada.Text_IO.Put_Line (File, "# comment");
         Ada.Text_IO.Put_Line (File, "a" & Character'Val (9) & "b");
         Ada.Text_IO.Put_Line (File, "1" & Character'Val (9) & "2");
         Ada.Text_IO.Put_Line (File, "3");
         Ada.Text_IO.Close (File);
         declare
            Unused : constant Fixture_Reader.Table :=
              Fixture_Reader.Read (Path);
         begin
            Assert (False, "bad row must raise");
         end;
      exception
         when Error : Fixture_Reader.Fixture_Error =>
            Assert
              (Ada.Exceptions.Exception_Message (Error)
               = "fixture line 4: got 1 fields, want 2",
               "bad row names the line");
      end Fixture_Bad_Row;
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
           ("Fixture row counts", Contracts.Fixture_Row_Counts'Access));
      Tests.Add_Test
        (Caller.Create ("Fixture bad row", Contracts.Fixture_Bad_Row'Access));
      Tests.Add_Test
        (Caller.Create ("Float helpers", Contracts.Float_Helpers'Access));
      Tests.Add_Test
        (Caller.Create
           ("Replay contracts", Contracts.Replay_Contracts'Access));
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
