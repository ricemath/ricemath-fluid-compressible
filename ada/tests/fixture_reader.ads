--  Test code: reads the tab-separated fixtures of tests/fixtures/.
--  The rules are those of go/internal/fixture and tests/common/.
with Ada.Containers.Indefinite_Vectors;
with Ada.Containers.Vectors;
with Ada.Strings.Unbounded;

package Fixture_Reader is
   package Field_Vectors is new
     Ada.Containers.Indefinite_Vectors (Positive, String);
   package Row_Vectors is new
     Ada.Containers.Vectors
       (Positive, Field_Vectors.Vector, Field_Vectors."=");
   type Table is record
      Name    : Ada.Strings.Unbounded.Unbounded_String;
      Columns : Field_Vectors.Vector;
      Rows    : Row_Vectors.Vector;
   end record;
   --  A bad row raises Ada.IO_Exceptions.Data_Error. The message names the
   --  line, as "<name> line N: ...".
   function Parse (Name : String; Lines : Field_Vectors.Vector) return Table;
   function Read (Path : String) return Table;
   function Split (Line : String) return Field_Vectors.Vector;
   --  The column index, or 0 when the column is absent.
   function Col (Item : Table; Name : String) return Natural;
   function Field
     (Item : Table; Row : Positive; Column : String) return String;
   --  A number field: nan, inf, -inf or a decimal text.
   function Number (Text : String) return Long_Float;
   function Is_Absent (Text : String) return Boolean is (Text = "-");
end Fixture_Reader;
