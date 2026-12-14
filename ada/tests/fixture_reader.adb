with Ada.IO_Exceptions;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ada.Unchecked_Conversion;
with Interfaces;

package body Fixture_Reader is
   use Ada.Strings.Unbounded;
   use type Ada.Containers.Count_Type;
   function From_Bits is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);

   procedure Fail (Name : String; Line : Positive; Text : String)
   with No_Return;
   procedure Fail (Name : String; Line : Positive; Text : String) is
   begin
      raise Ada.IO_Exceptions.Data_Error
        with Name & " line" & Positive'Image (Line) & ": " & Text;
   end Fail;

   function Split (Line : String) return Field_Vectors.Vector is
      Result : Field_Vectors.Vector;
      First  : Positive := Line'First;
   begin
      for Index in Line'Range loop
         if Line (Index) = ASCII.HT then
            Result.Append (Line (First .. Index - 1));
            First := Index + 1;
         end if;
      end loop;
      Result.Append (Line (First .. Line'Last));
      return Result;
   end Split;

   function Parse (Name : String; Lines : Field_Vectors.Vector) return Table is
      Result : Table;
      Header : Boolean := False;
   begin
      Result.Name := To_Unbounded_String (Name);
      for Number in 1 .. Positive (Lines.Length) loop
         declare
            Text : constant String := Lines (Number);
         begin
            if Text'Length = 0 or else Text (Text'First) /= '#' then
               if not Header then
                  if Text'Length = 0 then
                     Fail (Name, Number, "empty header");
                  end if;
                  Result.Columns := Split (Text);
                  Header := True;
               else
                  declare
                     Fields : constant Field_Vectors.Vector := Split (Text);
                  begin
                     if Fields.Length /= Result.Columns.Length then
                        Fail
                          (Name, Number,
                           "got"
                           & Ada.Containers.Count_Type'Image (Fields.Length)
                           & " fields, want"
                           & Ada.Containers.Count_Type'Image
                               (Result.Columns.Length));
                     end if;
                     Result.Rows.Append (Fields);
                  end;
               end if;
            end if;
         end;
      end loop;
      if not Header then
         raise Ada.IO_Exceptions.Data_Error with Name & ": no header";
      end if;
      return Result;
   end Parse;

   function Read (Path : String) return Table is
      File  : Ada.Text_IO.File_Type;
      Lines : Field_Vectors.Vector;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Lines.Append (Ada.Text_IO.Get_Line (File));
      end loop;
      Ada.Text_IO.Close (File);
      return Parse (Path, Lines);
   end Read;

   function Col (Item : Table; Name : String) return Natural is
   begin
      for Index in 1 .. Positive (Item.Columns.Length) loop
         if Item.Columns (Index) = Name then
            return Index;
         end if;
      end loop;
      return 0;
   end Col;

   function Field (Item : Table; Row : Positive; Column : String) return String
   is
      Index : constant Natural := Col (Item, Column);
   begin
      if Index = 0 then
         raise Ada.IO_Exceptions.Data_Error
           with To_String (Item.Name) & ": no column " & Column;
      end if;
      return Item.Rows (Row) (Index);
   end Field;

   function Number (Text : String) return Long_Float is
   begin
      if Text = "nan" then
         return From_Bits (16#7FF8_0000_0000_0000#);
      elsif Text = "inf" or else Text = "infinity" then
         return From_Bits (16#7FF0_0000_0000_0000#);
      elsif Text = "-inf" or else Text = "-infinity" then
         return From_Bits (16#FFF0_0000_0000_0000#);
      elsif Text'Length = 0
        or else Ada.Strings.Fixed.Index (Text, "#") /= 0
        or else Ada.Strings.Fixed.Index (Text, "_") /= 0
        or else Ada.Strings.Fixed.Index (Text, " ") /= 0
      then
         raise Ada.IO_Exceptions.Data_Error with "bad number """ & Text & """";
      end if;
      return Long_Float'Value (Text);
   exception
      when Constraint_Error =>
         raise Ada.IO_Exceptions.Data_Error with "bad number """ & Text & """";
   end Number;
end Fixture_Reader;
