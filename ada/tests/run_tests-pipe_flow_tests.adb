--  Copyright (c) 2026 Kevin J. Rice
with Ada.Text_IO;
with Ricemath_Pipe_Flow;

separate (Run_Tests)
package body Pipe_Flow_Tests is
   use AUnit.Assertions;
   use Ricemath_Fluid_Compressible;
   package P is new Ricemath_Pipe_Flow (Long_Float, Float_64);
   package F renames Float_64;
   type Row is array (1 .. 8) of Long_Float;
   type Rows is array (Positive range <>) of Row;
   Max_Rows : constant := 32;
   --  Reads the rows of tests/pipe_flow/refs.rs in place. Section 1 is the
   --  isothermal table (8 columns), section 2 the adiabatic one (6).
   procedure Load (Iso, Adi : out Rows; Iso_Count, Adi_Count : out Natural);
   procedure Load (Iso, Adi : out Rows; Iso_Count, Adi_Count : out Natural) is
      File    : Ada.Text_IO.File_Type;
      Section : Natural := 0;
   begin
      Iso := [others => [others => 0.0]];
      Adi := [others => [others => 0.0]];
      Iso_Count := 0;
      Adi_Count := 0;
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "tests/pipe_flow/refs.rs");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line  : constant String := Ada.Text_IO.Get_Line (File);
            Item  : Row := [others => 0.0];
            Count : Natural := 0;
            Start : Natural := 0;
            Clean : String (1 .. Line'Length);
            Last  : Natural := 0;
         begin
            if Line'Length > 5 and then Line (1 .. 5) = "pub(c" then
               Section := Section + 1;
            elsif Section > 0
              and then Line'Length > 6
              and then Line (Line'First .. Line'First + 4) = "    ["
            then
               for C of Line loop
                  if C /= '_' and then C /= ' ' then
                     Last := Last + 1;
                     Clean (Last) := C;
                  end if;
               end loop;
               --  Clean is "[a,b,...],": split at commas and brackets.
               Start := 2;
               for I in 2 .. Last loop
                  if Clean (I) = ',' or else Clean (I) = ']' then
                     if I > Start then
                        Count := Count + 1;
                        Item (Count) :=
                          Long_Float'Value (Clean (Start .. I - 1));
                     end if;
                     Start := I + 1;
                  end if;
                  exit when Clean (I) = ']';
               end loop;
               if Section = 1 then
                  Iso_Count := Iso_Count + 1;
                  Iso (Iso_Count) := Item;
               else
                  Adi_Count := Adi_Count + 1;
                  Adi (Adi_Count) := Item;
               end if;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
   end Load;
   function Near (Got, Want, Tol : Long_Float) return Boolean
   is (abs (Got - Want) <= Tol * abs (Want));
   procedure Run is
      Iso, Adi             : Rows (1 .. Max_Rows);
      Iso_Count, Adi_Count : Natural;
      Gas                  : constant Long_Float := 287.05;
   begin
      Load (Iso, Adi, Iso_Count, Adi_Count);
      Assert (Iso_Count > 0 and then Adi_Count > 0, "reference rows read");
      for K in 1 .. Iso_Count loop
         declare
            R     : Row renames Iso (K);
            Flow  : constant P.Isothermal_Result :=
              P.Isothermal_Mass_Flux
                (R (1), R (8), R (3), R (4), R (5), R (6), R (7));
            Out_P : constant F.Result :=
              P.Isothermal_Outlet_Pressure
                (R (1), R (2), R (3), R (4), R (5), R (6), R (7));
            In_P  : constant F.Result :=
              P.Isothermal_Inlet_Pressure
                (R (8), R (2), R (3), R (4), R (5), R (6), R (7));
         begin
            Assert (Flow.Ok and then not Flow.Value.Choked, "iso ok");
            Assert (Near (Flow.Value.Mass_Flux, R (2), 1.0e-9), "iso flux");
            Assert
              (Out_P.Ok and then Near (Out_P.Value, R (8), 1.0e-9),
               "iso outlet pressure");
            Assert
              (In_P.Ok and then Near (In_P.Value, R (1), 1.0e-9),
               "iso inlet pressure");
         end;
      end loop;
      for K in 1 .. Adi_Count loop
         declare
            R    : Row renames Adi (K);
            Flow : constant P.Adiabatic_Result :=
              P.Adiabatic_Mass_Flux
                (R (1), 3.0e5, 300.0, 3.0e5 * R (5), Gas, R (3));
         begin
            Assert (Flow.Ok and then not Flow.Value.Choked, "adi ok");
            Assert (Near (Flow.Value.Mach1, R (2), 1.0e-8), "adi mach1");
            Assert (Near (Flow.Value.Mach2, R (4), 1.0e-8), "adi mach2");
            Assert
              (Near (Flow.Value.Temperature2, 300.0 * R (6), 1.0e-9),
               "adi temperature");
         end;
      end loop;
      declare
         Choked : constant P.Adiabatic_Result :=
           P.Adiabatic_Mass_Flux (1.4, 3.0e5, 300.0, 1.0e3, Gas, 32.0);
         Q      : constant F.Result :=
           P.Volumetric_Flow_At_Reference (2.0, Gas, 101_325.0, 273.15);
         Ratio  : constant F.Result := P.Isothermal_Choke_Pressure_Ratio (0.0);
         Bad    : constant P.Isothermal_Result :=
           P.Isothermal_Mass_Flux (0.0, 4.5e5, 300.0, Gas, 0.02, 100.0, 0.05);
         Bad_V  : constant F.Result :=
           P.Volumetric_Flow_At_Reference (1.0, Gas, 1.0e5, 0.0);
      begin
         Assert
           (Choked.Ok
            and then Choked.Value.Choked
            and then Choked.Value.Mach2 = 1.0,
            "adiabatic choke");
         Assert
           (Q.Ok
            and then Near (Q.Value, 2.0 * Gas * 273.15 / 101_325.0, 1.0e-14),
            "volume flow");
         Assert (Ratio.Ok and then Ratio.Value = 1.0, "zero loss ratio");
         Assert
           (not Bad.Ok
            and then Bad.Kind = Invalid_Input
            and then Bad.Failure.Name = "p1",
            "invalid p1");
         Assert
           (not Bad_V.Ok
            and then Bad_V.Kind = Invalid_Input
            and then Bad_V.Failure.Name = "reference_temperature",
            "invalid reference temperature");
      end;
   end Run;
end Pipe_Flow_Tests;

