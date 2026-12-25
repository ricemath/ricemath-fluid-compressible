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
   --  Measured overloads: one measured number per input, in plain-call
   --  order. Without R the inputs are independent. The nominal value is the
   --  plain result. Gradients come from extrapolated central differences.
   function Vibrational_Gamma
     (Gamma, Theta_V, Temperature : F.Measured) return F.Measured_Result;
   function Vibrational_Gamma
     (Gamma, Theta_V, Temperature : F.Measured; R : F.Correlation)
      return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 3
       and then R'Length (2) = 3
       and then R'First (1) = 1
       and then R'First (2) = 1;
   function Vibrational_Isentropic_Mach
     (Gamma, Theta_V, Total_Temperature, Temperature : F.Measured)
      return F.Measured_Result;
   function Vibrational_Isentropic_Mach
     (Gamma, Theta_V, Total_Temperature, Temperature : F.Measured;
      R                                              : F.Correlation)
      return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 4
       and then R'Length (2) = 4
       and then R'First (1) = 1
       and then R'First (2) = 1;
   function Vibrational_Isentropic_Pressure_Ratio
     (Gamma, Theta_V, Total_Temperature, Temperature : F.Measured)
      return F.Measured_Result;
   function Vibrational_Isentropic_Pressure_Ratio
     (Gamma, Theta_V, Total_Temperature, Temperature : F.Measured;
      R                                              : F.Correlation)
      return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 4
       and then R'Length (2) = 4
       and then R'First (1) = 1
       and then R'First (2) = 1;
   function Vibrational_Normal_Shock
     (Gamma, Theta_V, Mach, Temperature : F.Measured)
      return F.Measured_Set_Result;
   function Vibrational_Normal_Shock
     (Gamma, Theta_V, Mach, Temperature : F.Measured; R : F.Correlation)
      return F.Measured_Set_Result
   with
     Pre =>
       R'Length (1) = 4
       and then R'Length (2) = 4
       and then R'First (1) = 1
       and then R'First (2) = 1;

end Ricemath_Vibrational;
