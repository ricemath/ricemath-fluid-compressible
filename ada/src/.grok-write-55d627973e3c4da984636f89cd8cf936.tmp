--  Copyright (c) 2026 Kevin J. Rice
with Ricemath_Fluid_Compressible; use Ricemath_Fluid_Compressible;

generic
   type Real is digits <>;
   with package F is new Ricemath_Fluid_Compressible.Numerics (Real);
package Ricemath_Vibrational with SPARK_Mode => Off is
   --  Thermally perfect gas with one vibration mode. No gas-data table.
   --  Gamma is the low-temperature ratio of specific heats.
   --  Theta_V and the temperatures share one absolute unit.
   --  Invalid_Input names "value" for Theta_V and the temperatures.
   --  No_Value: a result is not finite.
   type Vibrational_Shock is record
      Pressure_Ratio    : Real;
      Density_Ratio     : Real;
      Temperature_Ratio : Real;
   end record;
   type Shock_Result
     (Ok                         : Boolean;
      Kind                       : Error_Kind;
      Name_Length, Reason_Length : Text_Length)
   is record
      case Ok is
         when True =>
            Value : Vibrational_Shock;

         when False =>
            Failure : Error (Kind, Name_Length, Reason_Length);
      end case;
   end record;
   function Vibrational_Gamma
     (Gamma, Theta_V, Temperature : Real) return F.Result;
   function Vibrational_Isentropic_Mach
     (Gamma, Theta_V, Total_Temperature, Temperature : Real) return F.Result;
   function Vibrational_Isentropic_Pressure_Ratio
     (Gamma, Theta_V, Total_Temperature, Temperature : Real) return F.Result;
   function Vibrational_Normal_Shock
     (Gamma, Theta_V, Mach, Temperature : Real) return Shock_Result;
end Ricemath_Vibrational;
