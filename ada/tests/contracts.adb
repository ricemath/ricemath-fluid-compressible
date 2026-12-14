with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Fluid_Compressible.Float_32;
with Ricemath_Fluid_Compressible.Float_64;

package body Contracts is
   use AUnit.Assertions;
   use Ricemath_Fluid_Compressible;

   procedure Version_Matches_Cargo (Object : in out Test) is
      pragma Unreferenced (Object);
      File : Ada.Text_IO.File_Type;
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
      Invalid : constant Error :=
        (Invalid_Input, 4, 1, "x", "mach");
      Missing : constant Error := (No_Value, 0, 1, "r");
      Failed : constant Error := (No_Convergence, 0, 1, "r");
      Empty : constant Error := (Invalid_Input, 0, 0, "", "");
   begin
      Assert (Display (Invalid) = "invalid input mach: x", "invalid input");
      Assert (Display (Missing) = "no value: r", "no value");
      Assert (Display (Failed) = "no convergence: r", "no convergence");
      Assert (Display (Empty) = "invalid input : ", "empty strings");
      Assert (Subsonic /= Supersonic and Weak /= Strong, "branch choices");
   end Error_Texts;

   procedure Constants_And_Results (Object : in out Test) is
      pragma Unreferenced (Object);
      package F32 renames Ricemath_Fluid_Compressible.Float_32;
      package F64 renames Ricemath_Fluid_Compressible.Float_64;
      Good : constant F32.Result := (True, No_Value, 0, 0, 1.0);
      Bad : constant F64.Result :=
        (False, No_Value, 0, 1, (No_Value, 0, 1, "r"));
   begin
      Assert (F32.Zero = 0.0 and F64.Zero = 0.0, "zero");
      Assert (F32.One = 1.0 and F64.One = 1.0, "one");
      Assert (F32.Two = 2.0 and F64.Two = 2.0, "two");
      Assert (F32.Half = 0.5 and F64.Half = 0.5, "half");
      Assert (F32.Pi = 16#1.921FB6#E+1, "f32 pi bits");
      Assert (F64.Pi = 16#1.921FB54442D18#E+1, "f64 pi bits");
      Assert (F32.Frac_Pi_2 = 16#1.921FB6#E+0, "f32 half pi bits");
      Assert (F64.Frac_Pi_2 = 16#1.921FB54442D18#E+0, "f64 half pi bits");
      Assert (F32.Epsilon = 2.0 ** (-23), "f32 epsilon");
      Assert (F64.Epsilon = 2.0 ** (-52), "f64 epsilon");
      Assert (F32.Max = 16#F.FFFFF#E+31, "f32 max");
      Assert (F64.Max = 16#F.FFFFFFFFFFFF8#E+255, "f64 max");
      Assert (F32.Min_Positive = 2.0 ** (-126), "f32 min normal");
      Assert (F64.Min_Positive = 2.0 ** (-1022), "f64 min normal");
      Assert (F32.Mantissa_Digits = 24 and F64.Mantissa_Digits = 53,
              "mantissa bits");
      Assert (F32.NaN /= F32.NaN and F64.NaN /= F64.NaN, "quiet NaNs");
      Assert (Good.Ok and then Good.Value = 1.0, "success value");
      Assert (not Bad.Ok and then Display (Bad.Failure) = "no value: r",
              "failure value");
   end Constants_And_Results;
end Contracts;
