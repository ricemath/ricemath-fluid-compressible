--  Copyright (c) 2026 Kevin J. Rice
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ricemath_Nozzle_Pipeline;

separate (Run_Tests)
package body Nozzle_Pipeline_Tests is
   use AUnit.Assertions;
   use Ricemath_Fluid_Compressible;
   package N is new Ricemath_Nozzle_Pipeline (Long_Float, Float_64);
   package F renames Float_64;
   type Row is array (1 .. 11) of Long_Float;
   function Near (Got, Want, Tol : Long_Float) return Boolean
   is (abs (Got - Want) <= Tol * abs (Want));

   --  Numbers of a line from position From: separated by tab, comma or
   --  bracket; underscores are dropped.
   procedure Parse (Line : String; From : Positive; Item : out Row);
   procedure Parse (Line : String; From : Positive; Item : out Row) is
      Count : Natural := 0;
      Text  : String (1 .. Line'Length) := [others => ' '];
      Last  : Natural := 0;
   begin
      Item := [others => 0.0];
      for I in From .. Line'Last loop
         declare
            Ch : constant Character := Line (I);
         begin
            if Ch = Character'Val (9)
              or else Ch = ','
              or else Ch = ']'
              or else Ch = ';'
            then
               if Last > 0 then
                  Count := Count + 1;
                  exit when Count > Item'Last;
                  Item (Count) := Long_Float'Value (Text (1 .. Last));
                  Last := 0;
               end if;
            elsif Ch /= '_' and then Ch /= ' ' and then Ch /= '[' then
               Last := Last + 1;
               Text (Last) := Ch;
            end if;
         end;
      end loop;
      if Last > 0 and then Count < Item'Last then
         Item (Count + 1) := Long_Float'Value (Text (1 .. Last));
      end if;
   end Parse;

   generic
      with procedure Visit (R : Row);
   procedure For_Each_Tsv (Tag : String);
   procedure For_Each_Tsv (Tag : String) is
      File : Ada.Text_IO.File_Type;
      Seen : Natural := 0;
   begin
      Ada.Text_IO.Open
        (File, Ada.Text_IO.In_File, "tests/data/nozzle_reference.tsv");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            Tab  : constant Natural :=
              Ada.Strings.Fixed.Index (Line, "" & Character'Val (9));
            R    : Row;
         begin
            if Tab > 1 and then Line (Line'First .. Tab - 1) = Tag then
               Parse (Line, Tab + 1, R);
               Seen := Seen + 1;
               Visit (R);
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Seen > 0, "rows of " & Tag);
   end For_Each_Tsv;

   generic
      with procedure Visit (R : Row);
   procedure For_Each_Rust_Row (Path, Name : String);
   procedure For_Each_Rust_Row (Path, Name : String) is
      File : Ada.Text_IO.File_Type;
      Seen : Natural := 0;
      Mark : Boolean := False;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            R    : Row;
         begin
            if Ada.Strings.Fixed.Index (Line, "const " & Name & ":") > 0 then
               Mark := True;
            elsif Mark
              and then Line'Length > 5
              and then Line (Line'First .. Line'First + 4) = "    ["
            then
               Parse (Line, Line'First, R);
               Seen := Seen + 1;
               Visit (R);
            elsif Mark
              and then Line'Length > 0
              and then Line (Line'First) = ']'
            then
               Mark := False;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Seen > 0, "rows of " & Name);
   end For_Each_Rust_Row;

   function Rust_Const (Name : String) return Long_Float;
   function Rust_Const (Name : String) return Long_Float is
      File   : Ada.Text_IO.File_Type;
      Result : Long_Float := 0.0;
      Found  : Boolean := False;
   begin
      Ada.Text_IO.Open
        (File, Ada.Text_IO.In_File, "tests/pipeline/refs_compression.rs");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            Eq   : constant Natural := Ada.Strings.Fixed.Index (Line, "=");
            R    : Row;
         begin
            if Eq > 0
              and then Ada.Strings.Fixed.Index (Line, "const " & Name & ":")
                       > 0
            then
               Parse (Line, Eq + 1, R);
               Result := R (1);
               Found := True;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Found, "constant " & Name);
      return Result;
   end Rust_Const;

   procedure Good (Got : F.Result; Want, Tol : Long_Float; What : String);
   procedure Good (Got : F.Result; Want, Tol : Long_Float; What : String) is
   begin
      Assert (Got.Ok and then Near (Got.Value, Want, Tol), What);
   end Good;

   function Tol_Of (Area_Ratio, Fine, Coarse : Long_Float) return Long_Float
   is (if Area_Ratio < 1.01 then Coarse else Fine);

   procedure Check_Critical (R : Row);
   procedure Check_Critical (R : Row) is
   begin
      Good (N.Critical_Pressure_Ratio (R (1)), R (2), 1.0e-11, "critical");
   end Check_Critical;
   procedure Check_Choked_Param (R : Row);
   procedure Check_Choked_Param (R : Row) is
   begin
      Good (N.Choked_Flow_Parameter (R (1)), R (2), 1.0e-11, "choked param");
   end Check_Choked_Param;
   procedure Check_Param (R : Row);
   procedure Check_Param (R : Row) is
   begin
      Good (N.Mass_Flow_Parameter (R (2), R (1)), R (3), 1.0e-11, "param");
   end Check_Param;
   procedure Check_Ratios (R : Row);
   procedure Check_Ratios (R : Row) is
      P   : constant N.Ratios_Result :=
        N.Nozzle_Pressure_Ratios (R (2), R (1));
      Tol : constant Long_Float := Tol_Of (R (2), 1.0e-11, 1.0e-8);
   begin
      Assert (P.Ok, "ratios ok");
      Assert (Near (P.Value.R1, R (3), Tol), "r1");
      Assert (Near (P.Value.R2, R (4), Tol), "r2");
      Assert (Near (P.Value.R3, R (5), Tol), "r3");
   end Check_Ratios;
   procedure Check_Cf (R : Row);
   procedure Check_Cf (R : Row) is
   begin
      Good
        (N.Thrust_Coefficient (R (2), R (3), R (1)),
         R (4),
         Tol_Of (R (2), 1.0e-11, 1.0e-8),
         "cf");
   end Check_Cf;
   procedure Check_Regime (R : Row);
   procedure Check_Regime (R : Row) is
      G : constant N.Regime_Result := N.Nozzle_Regime_Of (R (2), R (3), R (1));
   begin
      Assert
        (G.Ok and then N.Nozzle_Regime'Pos (G.Value) = Integer (R (4)),
         "regime");
   end Check_Regime;
   procedure Check_Shock (R : Row);
   procedure Check_Shock (R : Row) is
      S   : constant N.Shock_Result :=
        N.Nozzle_Shock_Location (R (2), R (3), R (1));
      Tol : constant Long_Float := Tol_Of (R (2), 1.0e-10, 1.0e-7);
   begin
      Assert (S.Ok, "shock ok");
      Assert (Near (S.Value.Shock_Mach, R (4), Tol), "shock mach");
      Assert (Near (S.Value.Shock_Area_Ratio, R (5), Tol), "shock area");
      Assert (Near (S.Value.Exit_Mach, R (6), Tol), "exit mach");
      Assert (Near (S.Value.Total_Pressure_Ratio, R (7), Tol), "pt");
   end Check_Shock;
   procedure Check_Mdot (R : Row);
   procedure Check_Mdot (R : Row) is
   begin
      Good
        (N.Choked_Mass_Flow (R (1), R (2), R (3), R (4), R (5)),
         R (6),
         1.0e-11,
         "mdot");
      Good
        (N.Throat_Area_For_Mass_Flow (R (6), R (2), R (3), R (4), R (5)),
         R (1),
         1.0e-11,
         "area");
   end Check_Mdot;
   procedure Check_Discharge (R : Row);
   procedure Check_Discharge (R : Row) is
      D : constant N.Discharge_Result :=
        N.Discharge_Mass_Flow
          (R (1), R (2), R (3), R (4), R (5), R (6), R (7));
   begin
      Assert
        (D.Ok
         and then Near (D.Value.Mass_Flow, R (8), 1.0e-11)
         and then D.Value.Choked = (Integer (R (9)) = 1),
         "discharge");
   end Check_Discharge;
   procedure Check_Cstar (R : Row);
   procedure Check_Cstar (R : Row) is
   begin
      Good
        (N.Characteristic_Velocity (R (1), R (2), R (3)),
         R (4),
         1.0e-11,
         "c*");
   end Check_Cstar;
   procedure Check_Isp (R : Row);
   procedure Check_Isp (R : Row) is
   begin
      Good (N.Specific_Impulse (R (1), R (2)), R (3), 1.0e-11, "isp");
   end Check_Isp;

   procedure Each_Critical is new For_Each_Tsv (Check_Critical);
   procedure Each_Choked_Param is new For_Each_Tsv (Check_Choked_Param);
   procedure Each_Param is new For_Each_Tsv (Check_Param);
   procedure Each_Ratios is new For_Each_Tsv (Check_Ratios);
   procedure Each_Cf is new For_Each_Tsv (Check_Cf);
   procedure Each_Regime is new For_Each_Tsv (Check_Regime);
   procedure Each_Shock is new For_Each_Tsv (Check_Shock);
   procedure Each_Mdot is new For_Each_Tsv (Check_Mdot);
   procedure Each_Discharge is new For_Each_Tsv (Check_Discharge);
   procedure Each_Cstar is new For_Each_Tsv (Check_Cstar);
   procedure Each_Isp is new For_Each_Tsv (Check_Isp);

   Page_Input : constant N.Pipeline_Input :=
     N.New_Pipeline_Input (0.693, 277.15, 160_000.0, 0.340, 9.0e6, 2.0e6);

   procedure Check_Page (R : Row);
   procedure Check_Page (R : Row) is
      I : N.Pipeline_Input := Page_Input;
   begin
      I.Efficiency := R (2);
      declare
         Q : constant F.Result :=
           N.Pipeline_Flow (N.Pipeline_Formula'Val (Integer (R (1))), I);
      begin
         Assert
           (Q.Ok
            and then Near (Q.Value, R (4), 1.0e-12)
            and then Near (Q.Value, R (3), 1.0e-5),
            "page flow");
      end;
   end Check_Page;
   procedure Check_Case (R : Row);
   procedure Check_Case (R : Row) is
      Fm : constant N.Pipeline_Formula :=
        N.Pipeline_Formula'Val (Integer (R (1)));
      I  : N.Pipeline_Input :=
        N.New_Pipeline_Input (R (2), R (3), R (4), R (5), R (6), R (7));
   begin
      I.Z_Avg := R (8);
      I.Efficiency := R (9);
      I.Viscosity := R (10);
      Good (N.Pipeline_Flow (Fm, I), R (11), 1.0e-12, "flow");
      Good (N.Pipeline_Inlet_Pressure (Fm, I, R (11)), I.P1, 1.0e-10, "p1");
      Good (N.Pipeline_Outlet_Pressure (Fm, I, R (11)), I.P2, 1.0e-10, "p2");
      Good (N.Pipeline_Length (Fm, I, R (11)), I.Length, 1.0e-10, "length");
      Good (N.Pipeline_Diameter (Fm, I, R (11)), I.Diameter, 1.0e-10, "d");
   end Check_Case;
   procedure Each_Page is new For_Each_Rust_Row (Check_Page);
   procedure Each_Case is new For_Each_Rust_Row (Check_Case);

   procedure Run is
      Refs : constant String := "tests/pipeline/refs.rs";
   begin
      Each_Critical ("critical");
      Each_Choked_Param ("choked_param");
      Each_Param ("param");
      Each_Ratios ("ratios");
      Each_Cf ("cf");
      Each_Regime ("regime");
      Each_Shock ("shock");
      Each_Mdot ("choked_mdot");
      Each_Discharge ("discharge");
      Each_Cstar ("cstar");
      Each_Isp ("isp");
      Good (N.Thrust (0.001, 1.0e6, 1.5), 1500.0, 1.0e-15, "thrust");
      Each_Page (Refs, "PAGE");
      Each_Case (Refs, "CASES");
      declare
         All_Flows : constant N.Flow_All_Result :=
           N.Pipeline_Flow_All (Page_Input);
         Bad       : N.Pipeline_Input := Page_Input;
      begin
         Assert (All_Flows.Ok, "flow all");
         for Fm in N.Pipeline_Formula loop
            Assert
              (All_Flows.Value (Fm) = N.Pipeline_Flow (Fm, Page_Input).Value,
               "flow all order");
         end loop;
         Bad.P2 := Bad.P1;
         Assert
           (not N.Pipeline_Flow_All (Bad).Ok
            and then N.Pipeline_Flow_All (Bad).Kind = Invalid_Input,
            "flow all invalid");
      end;
      declare
         Refs_C : constant String := "tests/pipeline/refs_compression.rs";
         pragma Unreferenced (Refs_C);
         Poly   : constant F.Result := N.Polytropic_Exponent (1.4, 0.78);
         Eta    : constant F.Result :=
           N.Isentropic_Efficiency_From_Polytropic (10.0, 1.4, 0.78);
      begin
         Good
           (N.Isothermal_Work_Compression (1.0e5, 1.0e6, 300.0, 1.0),
            Rust_Const ("ISO_WORK"),
            1.0e-13,
            "iso work");
         Good
           (N.Isentropic_Work_Compression
              (300.0, 1.4, 1.0e5, 1.0e6, 1.0, 0.78),
            Rust_Const ("ISEN_WORK"),
            1.0e-13,
            "isentropic work");
         Good
           (N.Isentropic_T_Rise_Compression
              (286.8, 54_050.0, 432_400.0, 1.4, 1.0),
            Rust_Const ("T_RISE_ETA1"),
            1.0e-13,
            "t rise 1");
         Good
           (N.Isentropic_T_Rise_Compression
              (286.8, 54_050.0, 432_400.0, 1.4, 0.78),
            Rust_Const ("T_RISE_ETA078"),
            1.0e-13,
            "t rise 0.78");
         Good (Poly, Rust_Const ("POLY_EXP"), 1.0e-13, "poly exponent");
         Good
           (N.Polytropic_Efficiency_From_Exponent (1.4, Poly.Value),
            0.78,
            1.0e-13,
            "eta p");
         Good (Eta, Rust_Const ("ETA_S"), 1.0e-13, "eta s");
         Good
           (N.Polytropic_Efficiency_From_Isentropic (10.0, 1.4, Eta.Value),
            0.78,
            1.0e-12,
            "eta p back");
         Good (N.Compression_Power (100.0, 2.0), 200.0, 1.0e-15, "power");
         Good
           (N.Compression_Power_Mass (100.0, 0.02, 4.0),
            20_000.0,
            1.0e-15,
            "power mass");
      end;
      --  Invalid input: the first bad input is named.
      declare
         A : constant F.Result := N.Critical_Pressure_Ratio (1.0);
         B : constant F.Result :=
           N.Mass_Flow (0.0, 1.0, 1.0e6, 300.0, 1.4, 287.0);
         C : constant N.Discharge_Result :=
           N.Discharge_Mass_Flow (1.0, 1.0e6, 300.0, 2.0e6, 1.4, 287.0, 1.0);
         D : constant N.Shock_Result :=
           N.Nozzle_Shock_Location (2.0, 0.95, 1.4);
         E : constant F.Result :=
           N.Isentropic_Work_Compression (300.0, 1.0, 1.0e5, 1.0e6, 1.0, 0.78);
         G : constant F.Result :=
           N.Pipeline_Outlet_Pressure (N.Weymouth, Page_Input, 1.0e9);
      begin
         Assert (not A.Ok and then A.Kind = Invalid_Input, "gamma");
         Assert (not B.Ok and then B.Kind = Invalid_Input, "area");
         Assert (not C.Ok and then C.Kind = Invalid_Input, "back pressure");
         Assert (not D.Ok and then D.Kind = No_Value, "not shock inside");
         Assert (not E.Ok and then E.Kind = Invalid_Input, "k");
         Assert (not G.Ok and then G.Kind = No_Value, "outlet no value");
      end;
   end Run;
end Nozzle_Pipeline_Tests;
