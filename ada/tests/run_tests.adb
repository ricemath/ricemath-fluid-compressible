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
   package Contracts is
      type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
      procedure Version_Matches_Cargo (Object : in out Test);
      procedure Error_Texts (Object : in out Test);
      procedure Constants_And_Results (Object : in out Test);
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
      procedure Check_Regime is new Check_Equal (Regime);
      procedure Check_Branch is new Check_Equal (Shock_Branch);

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
         Check_Regime (Regime'Succ (Subsonic), Supersonic, "regimes");
         Check_Branch (Shock_Branch'Succ (Weak), Strong, "shock branches");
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
