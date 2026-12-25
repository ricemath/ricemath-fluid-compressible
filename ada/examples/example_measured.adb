--  Copyright (c) 2026 Kevin J. Rice
--  The plain call and the measured call of one function (see docs/ada.md).
with Ada.Long_Float_Text_IO;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ricemath_Fluid_Compressible;
with Ricemath_Isentropic;

procedure Example_Measured is
   package F renames Ricemath_Fluid_Compressible.Float_64;
   package I is new Ricemath_Isentropic (Long_Float, F);

   function Image (Item : Long_Float) return String;

   function Image (Item : Long_Float) return String is
      Text : String (1 .. 14);
   begin
      Ada.Long_Float_Text_IO.Put (Text, Item, Aft => 6, Exp => 0);
      return Ada.Strings.Fixed.Trim (Text, Ada.Strings.Both);
   end Image;

   Plain    : constant F.Result := I.Isentropic_Pressure_Ratio (1.4, 2.0);
   Measured : constant F.Measured_Result :=
     I.Isentropic_Pressure_Ratio ((1.4, 0.002), (2.0, 0.02));
begin
   if not Plain.Ok or else not Measured.Ok then
      Ada.Text_IO.Put_Line ("failed");
      return;
   end if;
   Ada.Text_IO.Put_Line ("Plain: " & Image (Plain.Value));
   Ada.Text_IO.Put_Line ("Value: " & Image (Measured.Item.Value));
   Ada.Text_IO.Put_Line ("Std_Dev: " & Image (Measured.Item.Std_Dev));
   Ada.Text_IO.Put_Line ("Grad (1): " & Image (Measured.Grad (1)));
   Ada.Text_IO.Put_Line ("Grad (2): " & Image (Measured.Grad (2)));
   Ada.Text_IO.Put_Line ("Remark: [" & F.Image (Measured.Remark) & "]");
end Example_Measured;
