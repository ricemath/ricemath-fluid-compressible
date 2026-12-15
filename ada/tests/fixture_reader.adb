--  Copyright (c) 2026 Kevin J. Rice
with Ada.Text_IO;

package body Fixture_Reader is
   use type Ada.Containers.Count_Type;
   function Split (Text : String) return Field_Vectors.Vector;
   function Split (Text : String) return Field_Vectors.Vector is
      Result : Field_Vectors.Vector;
      First  : Positive := Text'First;
   begin
      for I in Text'Range loop
         if Text (I) = Character'Val (9) then
            Result.Append (To_Unbounded_String (Text (First .. I - 1)));
            First := I + 1;
         end if;
      end loop;
      Result.Append (To_Unbounded_String (Text (First .. Text'Last)));
      return Result;
   end Split;
   function Read (Path : String) return Table is
      File   : Ada.Text_IO.File_Type;
      Result : Table;
      Line   : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Line := Line + 1;
         declare
            Text   : constant String := Ada.Text_IO.Get_Line (File);
            Fields : constant Field_Vectors.Vector := Split (Text);
         begin
            if Text'Length > 0 and then Text (Text'First) = '#' then
               null;
            elsif Result.Columns.Is_Empty and Text /= "" then
               Result.Columns := Fields;
            elsif Result.Columns.Is_Empty
              or else Fields.Length /= Result.Columns.Length
            then
               raise Fixture_Error
                 with
                   "fixture line"
                   & Line'Image
                   & ": invalid field count or header";
            else
               Result.Cells.Append_Vector (Fields);
               Result.Rows := Result.Rows + 1;
               Result.Lines.Append (To_Unbounded_String (Line'Image));
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      if Result.Columns.Is_Empty then
         raise Fixture_Error with "fixture has no header";
      end if;
      return Result;
   exception
      when others =>
         if Ada.Text_IO.Is_Open (File) then
            Ada.Text_IO.Close (File);
         end if;
         raise;
   end Read;
   function Col (Item : Table; Name : String) return Natural is
   begin
      for I in 1 .. Natural (Item.Columns.Length) loop
         if To_String (Item.Columns (I)) = Name then
            return I;
         end if;
      end loop;
      return 0;
   end Col;
   function Field (Item : Table; Row, Column : Positive) return String
   is (To_String
         (Item.Cells ((Row - 1) * Natural (Item.Columns.Length) + Column)));
   function Num (Text : String) return Long_Float
   is (if Text = "nan"
       then Ricemath_Fluid_Compressible.IEEE_Bits.Quiet_NaN
       elsif Text = "inf"
       then Ricemath_Fluid_Compressible.IEEE_Bits.Infinity
       elsif Text = "-inf"
       then -Ricemath_Fluid_Compressible.IEEE_Bits.Infinity
       else Long_Float'Value (Text));
   function Number
     (Item : Table; Row : Positive; Name : String) return Long_Float is
   begin
      return Num (Field (Item, Row, Col (Item, Name)));
   exception
      when Constraint_Error =>
         raise Fixture_Error
           with
             "fixture line"
             & To_String (Item.Lines (Row))
             & ": bad number in "
             & Name;
   end Number;
   package body Replays is
      function Run
        (Item     : Table;
         Name     : String;
         Evaluate :
           not null access function
             (Branch : String; Args : Arguments) return F.Result) return Report
      is
         Result : Report;
         Row    : Positive := 1;
         type History is record
            Row          : Natural := 0;
            Value, Bound : Long_Float := 0.0;
         end record;
         Last   : array (1 .. Item.Rows) of History;
         Used   : Natural := 0;
         function Text (Column : String) return String
         is (Field (Item, Row, Col (Item, Column)));
         function N (Column : String) return Long_Float
         is (Number (Item, Row, Column));
         procedure Require (Ok : Boolean; Reason : String);
         procedure Check (Y : Long_Float);
         procedure Require (Ok : Boolean; Reason : String) is
         begin
            if not Ok then
               raise Fixture_Error
                 with
                   "fixture line"
                   & To_String (Item.Lines (Row))
                   & ": "
                   & Reason;
            end if;
         end Require;
         procedure Check (Y : Long_Float) is
            O     : constant Long_Float := N ("o");
            Unit  : constant Long_Float :=
              Long_Float (F.Epsilon) * N ("scale");
            Bound : constant Long_Float := N ("k") * Unit;
            Slot  : Positive := Used + 1;
         begin
            if Unit > 0.0 then
               Result.Worst :=
                 Long_Float'Max (Result.Worst, abs (Y - O) / Unit);
            end if;
            Require (abs (Y - O) <= Bound, "route O");
            if Text ("x") /= "-" then
               Result.X_Rows := Result.X_Rows + 1;
               Require
                 (abs (Y - N ("x")) <= Bound + abs (N ("x") - O), "route X");
            end if;
            if Text ("mono") = "-" then
               return;
            end if;
            for I in 1 .. Used loop
               if Field (Item, Last (I).Row, Col (Item, "gamma"))
                 = Text ("gamma")
               then
                  Slot := I;
                  exit;
               end if;
            end loop;
            if Slot > Used then
               Used := Slot;
            else
               Result.Mono_Steps := Result.Mono_Steps + 1;
               Require
                 ((if Text ("mono") = "up"
                   then Last (Slot).Value - Y
                   else Y - Last (Slot).Value)
                  <= 2.0 * Long_Float'Max (Bound, Last (Slot).Bound),
                  "route P");
            end if;
            Last (Slot) := (Row, Y, Bound);
         end Check;
         procedure Replay_Row;
         procedure Replay_Row is
            Args  : Arguments (1 .. 3);
            Count : Natural := 0;
            E     : constant String := Text ("error");
         begin
            Result.Rows := Result.Rows + 1;
            for C of
              Split
                ("gamma" & Character'Val (9) & "a1" & Character'Val (9) & "a2")
            loop
               if Text (To_String (C)) /= "-" then
                  Count := Count + 1;
                  Args (Count) := F.From_F64 (N (To_String (C)));
               end if;
            end loop;
            declare
               Got : constant F.Result :=
                 Evaluate (Text ("branch"), Args (1 .. Count));
               use Ricemath_Fluid_Compressible;
            begin
               if E /= "-" then
                  Result.Error_Rows := Result.Error_Rows + 1;
                  Require
                    (not Got.Ok
                     and then (if E = "NoValue"
                               then Got.Failure.Kind = No_Value
                               else
                                 Got.Failure.Kind = Invalid_Input
                                 and then E
                                          = "InvalidInput:"
                                            & Got.Failure.Name),
                     "expected " & E);
               else
                  Require (Got.Ok, "unexpected error");
                  Check (F.To_F64 (Got.Value));
               end if;
            end;
         end Replay_Row;
      begin
         for I in 1 .. Item.Rows loop
            Row := I;
            if Text ("function") = Name then
               Replay_Row;
            end if;
         end loop;
         Require (Result.Rows > 0, "no rows of " & Name);
         return Result;
      end Run;
   end Replays;
end Fixture_Reader;
