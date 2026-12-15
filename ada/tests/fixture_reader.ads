with Ada.Containers.Indefinite_Vectors;
with Ricemath_Fluid_Compressible;
package Fixture_Reader is
   package Field_Vectors is new Ada.Containers.Indefinite_Vectors
     (Index_Type => Positive, Element_Type => String);
   type Table is record
      Columns : Field_Vectors.Vector;
      Rows    : Natural := 0;
      Cells   : Field_Vectors.Vector;
      Lines   : Field_Vectors.Vector;
   end record;
   Fixture_Error : exception;
   function Read (Path : String) return Table;
   function Col (Item : Table; Name : String) return Natural;
   function Field (Item : Table; Row, Column : Positive) return String;
   function Num (Text : String) return Long_Float;
   function Number (Item : Table; Row : Positive; Name : String)
      return Long_Float;
   generic
      type Real is digits <>;
      with package F is new Ricemath_Fluid_Compressible.Numerics (Real);
   package Replays is
      type Report is record
         Rows, Error_Rows, X_Rows, Mono_Steps : Natural := 0;
         Worst : Long_Float := 0.0;
      end record;
      function Run
        (Item : Table; Name : String;
         Evaluate : not null access function
           (Row : Positive) return F.Result) return Report;
   end Replays;
end Fixture_Reader;
