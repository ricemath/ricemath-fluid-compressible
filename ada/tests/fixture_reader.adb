--  Copyright (c) 2026 Kevin J. Rice
with Ada.Text_IO;

package body Fixture_Reader is

   use type Ada.Containers.Count_Type;

   Tab : constant Character := Character'Val (9);

   function Split (Text : String) return Field_Vectors.Vector;
   function Image (Value : Natural) return String;

   function Split (Text : String) return Field_Vectors.Vector is
      Result : Field_Vectors.Vector;
      First  : Positive := Text'First;
   begin
      for Index in Text'Range loop
         if Text (Index) = Tab then
            Result.Append (To_Unbounded_String (Text (First .. Index - 1)));
            First := Index + 1;
         end if;
      end loop;
      Result.Append (To_Unbounded_String (Text (First .. Text'Last)));
      return Result;
   end Split;

   function Image (Value : Natural) return String is
      Text : constant String := Natural'Image (Value);
   begin
      return Text (Text'First + 1 .. Text'Last);
   end Image;

   function Read (Path : String) return Table is
      File        : Ada.Text_IO.File_Type;
      Result      : Table;
      Line_No     : Natural := 0;
      Have_Header : Boolean := False;
   begin
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      exception
         when Ada.Text_IO.Name_Error | Ada.Text_IO.Use_Error =>
            raise Fixture_Error with "read fixture: " & Path;
      end;
      while not Ada.Text_IO.End_Of_File (File) loop
         Line_No := Line_No + 1;
         declare
            Text : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Text'Length > 0 and then Text (Text'First) = '#' then
               null;
            elsif not Have_Header then
               if Text'Length = 0 then
                  Ada.Text_IO.Close (File);
                  raise Fixture_Error
                    with "fixture line " & Image (Line_No) & ": empty header";
               end if;
               Result.Columns := Split (Text);
               Have_Header := True;
            else
               declare
                  Fields : constant Field_Vectors.Vector := Split (Text);
               begin
                  if Fields.Length /= Result.Columns.Length then
                     Ada.Text_IO.Close (File);
                     raise Fixture_Error
                       with
                         "fixture line "
                         & Image (Line_No)
                         & ": got "
                         & Image (Natural (Fields.Length))
                         & " fields, want "
                         & Image (Natural (Result.Columns.Length));
                  end if;
                  for Item of Fields loop
                     Result.Cells.Append (Item);
                  end loop;
                  Result.Rows := Result.Rows + 1;
                  Result.Lines.Append (To_Unbounded_String (Image (Line_No)));
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      if not Have_Header then
         raise Fixture_Error with "fixture has no header";
      end if;
      return Result;
   end Read;

   function Col (Item : Table; Name : String) return Natural is
   begin
      for Index in 1 .. Natural (Item.Columns.Length) loop
         if To_String (Item.Columns (Index)) = Name then
            return Index;
         end if;
      end loop;
      return 0;
   end Col;

   function Field (Item : Table; Row, Column : Positive) return String is
      Width : constant Natural := Natural (Item.Columns.Length);
   begin
      return To_String (Item.Cells ((Row - 1) * Width + Column));
   end Field;

   function Num (Text : String) return Long_Float is
      package Bits renames Ricemath_Fluid_Compressible.IEEE_Bits;
   begin
      if Text = "nan" then
         return Bits.Quiet_NaN;
      elsif Text = "inf" then
         return Bits.Infinity;
      elsif Text = "-inf" then
         return -Bits.Infinity;
      end if;
      return Long_Float'Value (Text);
   exception
      when Constraint_Error =>
         raise Fixture_Error with "bad number: " & Text;
   end Num;

   function Number
     (Item : Table; Row : Positive; Name : String) return Long_Float is
   begin
      return Num (Field (Item, Row, Col (Item, Name)));
   exception
      when Fixture_Error | Constraint_Error =>
         raise Fixture_Error
           with
             "fixture line "
             & To_String (Item.Lines (Row))
             & ": bad number in "
             & Name;
   end Number;

   package body Replays is
      type Previous is record
         Row          : Natural := 0;
         Value, Bound : Long_Float := 0.0;
      end record;
      type Previous_Array is array (Positive range <>) of Previous;
      type State (Capacity : Natural) is record
         Result   : Report;
         Failures : Unbounded_String;
         Last     : Previous_Array (1 .. Capacity);
         Used     : Natural := 0;
      end record;
      function Text
        (Item : Table; Row : Positive; Column : String) return String;
      procedure Fail
        (Item : Table; Ctx : in out State; Row : Positive; Reason : String);
      procedure Check_Value
        (Item : Table; Ctx : in out State; Row : Positive; Y : Long_Float);

      function Text
        (Item : Table; Row : Positive; Column : String) return String
      is (Field (Item, Row, Col (Item, Column)));
      procedure Fail
        (Item : Table; Ctx : in out State; Row : Positive; Reason : String) is
      begin
         Append
           (Ctx.Failures,
            "fixture line "
            & To_String (Item.Lines (Row))
            & ": "
            & Reason
            & Character'Val (10));
      end Fail;
      procedure Check_Value
        (Item : Table; Ctx : in out State; Row : Positive; Y : Long_Float)
      is
         O     : constant Long_Float := Number (Item, Row, "o");
         Unit  : constant Long_Float :=
           Long_Float (F.Epsilon) * Number (Item, Row, "scale");
         Bound : constant Long_Float := Number (Item, Row, "k") * Unit;
         Slot  : Positive := Ctx.Used + 1;
      begin
         if Unit > 0.0 then
            Ctx.Result.Worst :=
              Long_Float'Max (Ctx.Result.Worst, abs (Y - O) / Unit);
         end if;
         if not (abs (Y - O) <= Bound) then
            Fail (Item, Ctx, Row, "route O");
         end if;
         if Text (Item, Row, "x") /= "-" then
            Ctx.Result.X_Rows := Ctx.Result.X_Rows + 1;
            declare
               X : constant Long_Float := Number (Item, Row, "x");
            begin
               if not (abs (Y - X) <= Bound + abs (X - O)) then
                  Fail (Item, Ctx, Row, "route X");
               end if;
            end;
         end if;
         if Text (Item, Row, "mono") = "-" then
            return;
         end if;
         for Index in 1 .. Ctx.Used loop
            if Text (Item, Ctx.Last (Index).Row, "gamma")
              = Text (Item, Row, "gamma")
            then
               Slot := Index;
               exit;
            end if;
         end loop;
         if Slot <= Ctx.Used then
            Ctx.Result.Mono_Steps := Ctx.Result.Mono_Steps + 1;
            declare
               Step : constant Long_Float :=
                 (if Text (Item, Row, "mono") = "up"
                  then Y - Ctx.Last (Slot).Value
                  else Ctx.Last (Slot).Value - Y);
            begin
               if not (-Step
                       <= 2.0 * Long_Float'Max (Bound, Ctx.Last (Slot).Bound))
               then
                  Fail (Item, Ctx, Row, "route P");
               end if;
            end;
         else
            Ctx.Used := Ctx.Used + 1;
         end if;
         Ctx.Last (Slot) := (Row, Y, Bound);
      end Check_Value;
      procedure Check_Row
        (Item     : Table;
         Ctx      : in out State;
         Row      : Positive;
         Evaluate :
           not null access function
             (Branch : String; Args : Arguments) return F.Result);
      procedure Check_Row
        (Item     : Table;
         Ctx      : in out State;
         Row      : Positive;
         Evaluate :
           not null access function
             (Branch : String; Args : Arguments) return F.Result)
      is
         Args     : Arguments (1 .. 3);
         Count    : Natural := 0;
         Expected : constant String := Text (Item, Row, "error");
         Columns  : constant Field_Vectors.Vector :=
           Split ("gamma" & Tab & "a1" & Tab & "a2");
      begin
         Ctx.Result.Rows := Ctx.Result.Rows + 1;
         for Column of Columns loop
            if Text (Item, Row, To_String (Column)) /= "-" then
               Count := Count + 1;
               Args (Count) :=
                 F.From_F64 (Number (Item, Row, To_String (Column)));
            end if;
         end loop;
         declare
            Got : constant F.Result :=
              Evaluate (Text (Item, Row, "branch"), Args (1 .. Count));
            use Ricemath_Fluid_Compressible;
         begin
            if Expected /= "-" then
               Ctx.Result.Error_Rows := Ctx.Result.Error_Rows + 1;
               if Got.Ok then
                  Fail (Item, Ctx, Row, "expected " & Expected);
               elsif Expected = "NoValue" then
                  if Got.Failure.Kind /= No_Value then
                     Fail (Item, Ctx, Row, "expected NoValue");
                  end if;
               elsif Got.Failure.Kind /= Invalid_Input
                 or else Expected /= "InvalidInput:" & Got.Failure.Name
               then
                  Fail (Item, Ctx, Row, "expected " & Expected);
               end if;
            elsif not Got.Ok then
               Fail
                 (Item,
                  Ctx,
                  Row,
                  "unexpected error: " & Display (Got.Failure));
            else
               Check_Value (Item, Ctx, Row, F.To_F64 (Got.Value));
            end if;
         end;
      end Check_Row;
      function Run
        (Item     : Table;
         Name     : String;
         Evaluate :
           not null access function
             (Branch : String; Args : Arguments) return F.Result) return Report
      is
         Ctx : State (Item.Rows);
      begin
         for Row in 1 .. Item.Rows loop
            if Text (Item, Row, "function") = Name then
               Check_Row (Item, Ctx, Row, Evaluate);
            end if;
         end loop;
         if Ctx.Result.Rows = 0 then
            raise Fixture_Error with "no rows of " & Name;
         elsif Length (Ctx.Failures) > 0 then
            raise Fixture_Error
              with "failed rows: " & To_String (Ctx.Failures);
         end if;
         return Ctx.Result;
      end Run;
   end Replays;
end Fixture_Reader;
