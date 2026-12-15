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

end Fixture_Reader;
