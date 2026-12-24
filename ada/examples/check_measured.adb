--  Copyright (c) 2026 Kevin J. Rice
--  Check the measured isentropic overloads against the reference table.
--  Also compiles plain calls with bare literals (no qualified expressions).
with Ada.Command_Line;
with Ada.Text_IO;
with Ricemath_Fluid_Compressible;
with Ricemath_Isentropic;

procedure Check_Measured is
   package F is new Ricemath_Fluid_Compressible.Numerics (Long_Float);
   package I is new Ricemath_Isentropic (Long_Float, F);
   Path     : constant String :=
     (if Ada.Command_Line.Argument_Count > 0
      then Ada.Command_Line.Argument (1)
      else "tests/data/uncertain_reference.tsv");
   File     : Ada.Text_IO.File_Type;
   Rows     : Natural := 0;
   Failures : Natural := 0;

   function Close (A, B : Long_Float) return Boolean
   is (abs (A - B) <= 1.0E-12 * (1.0 + abs B));

   procedure Row (Line : String);
   procedure Row (Line : String) is
      Field : array (1 .. 10) of Natural;
      Last  : Natural := Line'First - 1;
      Start : array (1 .. 10) of Natural;
      Count : Natural := 0;
      function Num (K : Positive) return Long_Float
      is (Long_Float'Value (Line (Start (K) .. Field (K))));
   begin
      for K in Line'Range loop
         if Line (K) = ASCII.HT or else K = Line'Last then
            Count := Count + 1;
            if Count <= 10 then
               Start (Count) := Last + 1;
               Field (Count) := (if Line (K) = ASCII.HT then K - 1 else K);
            end if;
            Last := K;
         end if;
      end loop;
      if Count /= 10 or else Field (1) - Start (1) < 20
        or else Line (Start (1) .. Start (1) + 10) /= "isentropic_"
      then
         return;
      end if;
      declare
         Name   : constant String := Line (Start (1) .. Field (1));
         Gamma  : constant F.Measured := (Num (3), Num (5));
         Mach   : constant F.Measured := (Num (4), Num (6));
         R      : F.Measured_Result
           (True, Ricemath_Fluid_Compressible.No_Value, 0, 0, 2);
         Plain  : Long_Float;
         Ok     : Boolean;
      begin
         if Name = "isentropic_temperature_ratio" then
            R := I.Isentropic_Temperature_Ratio (Gamma, Mach);
            Plain :=
              I.Isentropic_Temperature_Ratio (Gamma.Value, Mach.Value).Value;
         elsif Name = "isentropic_pressure_ratio" then
            R := I.Isentropic_Pressure_Ratio (Gamma, Mach);
            Plain :=
              I.Isentropic_Pressure_Ratio (Gamma.Value, Mach.Value).Value;
         elsif Name = "isentropic_density_ratio" then
            R := I.Isentropic_Density_Ratio (Gamma, Mach);
            Plain :=
              I.Isentropic_Density_Ratio (Gamma.Value, Mach.Value).Value;
         elsif Name = "isentropic_area_ratio" then
            R := I.Isentropic_Area_Ratio (Gamma, Mach);
            Plain :=
              I.Isentropic_Area_Ratio (Gamma.Value, Mach.Value).Value;
         else
            return;
         end if;
         Rows := Rows + 1;
         Ok :=
           R.Item.Value = Plain
           and then Close (R.Item.Value, Num (7))
           and then Close (R.Grad (1), Num (8))
           and then Close (R.Grad (2), Num (9))
           and then Close (R.Item.Std_Dev, Num (10));
         if not Ok then
            Failures := Failures + 1;
            Ada.Text_IO.Put_Line ("MISMATCH " & Name);
         end if;
      end;
   end Row;
begin
   Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
   while not Ada.Text_IO.End_Of_File (File) loop
      declare
         Line : constant String := Ada.Text_IO.Get_Line (File);
      begin
         if Line'Length > 0 and then Line (Line'First) /= '#' then
            Row (Line);
         end if;
      end;
   end loop;
   Ada.Text_IO.Close (File);
   Ada.Text_IO.Put_Line (Rows'Image & " rows," & Failures'Image & " failures");
   if Rows = 0 or else Failures > 0 then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Check_Measured;
