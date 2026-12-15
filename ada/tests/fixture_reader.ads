--  Copyright (c) 2026 Kevin J. Rice
with Ada.Containers.Vectors;
with Ada.Strings.Unbounded;

--  Test code: reads the tab-separated oracle fixtures of tests/fixtures/.
package Fixture_Reader is
   use Ada.Strings.Unbounded;

   package Field_Vectors is new Ada.Containers.Vectors
     (Index_Type => Positive, Element_Type => Unbounded_String);

   type Table is record
      Columns : Field_Vectors.Vector;
      Rows    : Natural := 0;
      Cells   : Field_Vectors.Vector;
   end record;

   --  Raised for a bad file. The message names the line.
   Fixture_Error : exception;

   --  Skips comment lines. Raises Fixture_Error on a bad row.
   function Read (Path : String) return Table;

   --  Returns the column index (1 .. n), or 0 when the name is absent.
   function Col (Item : Table; Name : String) return Natural;

   --  Returns one field of a data row (Row and Column start at 1).
   function Field (Item : Table; Row, Column : Positive) return String;
end Fixture_Reader;
