with Ada.Long_Float_Text_IO;
with Ada.Strings.Fixed;
with Ricemath_Fluid_Compressible;
with Ricemath_Isentropic;
with Ricemath_Normal_Shock;
with Ricemath_Rayleigh;

function Example_Report return String is
   package F renames Ricemath_Fluid_Compressible.Float_64;
   package Isentropic is new Ricemath_Isentropic (Long_Float, F);
   package Shock is new Ricemath_Normal_Shock (Long_Float, F);
   package Heat is new Ricemath_Rayleigh (Long_Float, F);
   New_Line : constant Character := Character'Val (10);
   Gamma    : constant Long_Float := 1.4;
   Mach     : constant Long_Float := 2.0;

   function Image (Item : F.Result) return String;

   function Image (Item : F.Result) return String is
      Text : String (1 .. 12);
   begin
      if not Item.Ok then
         return Ricemath_Fluid_Compressible.Display (Item.Failure);
      end if;
      Ada.Long_Float_Text_IO.Put (Text, Item.Value, Aft => 6, Exp => 0);
      return Ada.Strings.Fixed.Trim (Text, Ada.Strings.Both);
   end Image;
begin
   return
     "T0/T: "
     & Image (Isentropic.Isentropic_Temperature_Ratio (Gamma, Mach))
     & New_Line
     & "p0/p: "
     & Image (Isentropic.Isentropic_Pressure_Ratio (Gamma, Mach))
     & New_Line
     & "p2/p1: "
     & Image (Shock.Normal_Shock_Pressure_Ratio (Gamma, Mach))
     & New_Line
     & "Rayleigh T/T*: "
     & Image (Heat.Rayleigh_Temperature_Ratio (Gamma, Mach))
     & New_Line
     & "Error: "
     & Image (Isentropic.Isentropic_Temperature_Ratio (1.0, Mach));
end Example_Report;
