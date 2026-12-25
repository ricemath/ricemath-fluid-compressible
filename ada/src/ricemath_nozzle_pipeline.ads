--  Copyright (c) 2026 Kevin J. Rice
with Ricemath_Fluid_Compressible; use Ricemath_Fluid_Compressible;

generic
   type Real is digits <>;
   with package F is new Ricemath_Fluid_Compressible.Numerics (Real);
package Ricemath_Nozzle_Pipeline with SPARK_Mode => Off is
   --  Perfect-gas nozzle flow, gas pipeline formulas and compressor work.
   --  SI units: pressure in Pa, temperature in K, gas constant in J/(kg K),
   --  area in m^2, flow in kg/s (nozzle) or m^3/s at the standard state
   --  (pipeline), work in J/mol, power in W. K is the ratio of specific
   --  heats. IEEE arithmetic is outside SPARK proof.
   type Nozzle_Regime is
     (Subsonic_Flow, Shock_Inside, Overexpanded, Design, Underexpanded);
   type Discharge_Flow is record
      Mass_Flow : Real;
      Choked    : Boolean;
   end record;
   type Pressure_Ratios is record
      R1, R2, R3 : Real;
   end record;
   --  Mach before the shock, area ratio at the shock, exit Mach, total
   --  pressure ratio across the shock.
   type Shock_Location is record
      Shock_Mach, Shock_Area_Ratio, Exit_Mach, Total_Pressure_Ratio : Real;
   end record;
   type Discharge_Result
     (Ok                         : Boolean;
      Kind                       : Error_Kind;
      Name_Length, Reason_Length : Text_Length)
   is record
      case Ok is
         when True =>
            Value : Discharge_Flow;

         when False =>
            Failure : Error (Kind, Name_Length, Reason_Length);
      end case;
   end record;
   type Ratios_Result
     (Ok                         : Boolean;
      Kind                       : Error_Kind;
      Name_Length, Reason_Length : Text_Length)
   is record
      case Ok is
         when True =>
            Value : Pressure_Ratios;

         when False =>
            Failure : Error (Kind, Name_Length, Reason_Length);
      end case;
   end record;
   type Regime_Result
     (Ok                         : Boolean;
      Kind                       : Error_Kind;
      Name_Length, Reason_Length : Text_Length)
   is record
      case Ok is
         when True =>
            Value : Nozzle_Regime;

         when False =>
            Failure : Error (Kind, Name_Length, Reason_Length);
      end case;
   end record;
   type Shock_Result
     (Ok                         : Boolean;
      Kind                       : Error_Kind;
      Name_Length, Reason_Length : Text_Length)
   is record
      case Ok is
         when True =>
            Value : Shock_Location;

         when False =>
            Failure : Error (Kind, Name_Length, Reason_Length);
      end case;
   end record;

   --  Invalid_Input names the first bad input. No_Value: not finite.
   function Mass_Flow_Parameter (Mach, K : Real) return F.Result;
   function Choked_Flow_Parameter (K : Real) return F.Result;
   function Mass_Flow
     (Area, Mach, P0, T0, K, R : Real) return F.Result;
   function Choked_Mass_Flow
     (Throat_Area, P0, T0, K, R : Real) return F.Result;
   function Throat_Area_For_Mass_Flow
     (Mdot, P0, T0, K, R : Real) return F.Result;
   function Critical_Pressure_Ratio (K : Real) return F.Result;
   function Discharge_Mass_Flow
     (Area, P0, T0, Back_Pressure, K, R, Discharge_Coefficient : Real)
      return Discharge_Result;
   function Nozzle_Pressure_Ratios
     (Area_Ratio, K : Real) return Ratios_Result;
   function Nozzle_Regime_Of
     (Area_Ratio, Back_Pressure_Ratio, K : Real) return Regime_Result;
   --  No_Value: the regime is not Shock_Inside.
   function Nozzle_Shock_Location
     (Area_Ratio, Back_Pressure_Ratio, K : Real) return Shock_Result;
   function Thrust_Coefficient
     (Area_Ratio, Ambient_Pressure_Ratio, K : Real) return F.Result;
   function Thrust (Throat_Area, P0, Coefficient : Real) return F.Result;
   function Characteristic_Velocity (T0, K, R : Real) return F.Result;
   function Specific_Impulse
     (Thrust_Coefficient, Characteristic_Velocity : Real) return F.Result;

   type Pipeline_Formula is
     (Weymouth,
      Panhandle_A,
      Panhandle_B,
      Spitzglass_High,
      Oliphant,
      Fritzsche,
      Muller,
      Igt);
   type Pipeline_Input is record
      Sg, T_Avg, Length, Diameter, P1, P2 : Real;
      Z_Avg, Efficiency, Viscosity        : Real;
      T_Std, P_Std                        : Real;
   end record;
   --  Defaults: t_std 288.7 K, p_std 101325 Pa, z 1, efficiency 1,
   --  viscosity 1e-5 Pa s.
   function New_Pipeline_Input
     (Sg, T_Avg, Length, Diameter, P1, P2 : Real) return Pipeline_Input;
   type Flow_Array is array (Pipeline_Formula) of Real;
   type Flow_All_Result
     (Ok                         : Boolean;
      Kind                       : Error_Kind;
      Name_Length, Reason_Length : Text_Length)
   is record
      case Ok is
         when True =>
            Value : Flow_Array;

         when False =>
            Failure : Error (Kind, Name_Length, Reason_Length);
      end case;
   end record;
   function Pipeline_Flow
     (Formula : Pipeline_Formula; Input : Pipeline_Input) return F.Result;
   --  The eight flows in the order of Pipeline_Formula.
   function Pipeline_Flow_All (Input : Pipeline_Input) return Flow_All_Result;
   function Pipeline_Inlet_Pressure
     (Formula : Pipeline_Formula; Input : Pipeline_Input; Q : Real)
      return F.Result;
   --  No_Value: Q above the flow at zero outlet pressure.
   function Pipeline_Outlet_Pressure
     (Formula : Pipeline_Formula; Input : Pipeline_Input; Q : Real)
      return F.Result;
   function Pipeline_Length
     (Formula : Pipeline_Formula; Input : Pipeline_Input; Q : Real)
      return F.Result;
   --  No_Value: no diameter between 1e-4 m and 1e3 m gives Q.
   function Pipeline_Diameter
     (Formula : Pipeline_Formula; Input : Pipeline_Input; Q : Real)
      return F.Result;

   Gas_Constant : constant Long_Float := 8.31446261815324;
   function Isothermal_Work_Compression
     (P1, P2, T, Z : Real) return F.Result;
   function Isentropic_Work_Compression
     (T1, K, P1, P2, Z, Eta : Real) return F.Result;
   function Isentropic_T_Rise_Compression
     (T1, P1, P2, K, Eta : Real) return F.Result;
   function Polytropic_Exponent (K, Eta_P : Real) return F.Result;
   function Polytropic_Efficiency_From_Exponent
     (K, N : Real) return F.Result;
   function Isentropic_Efficiency_From_Polytropic
     (Pressure_Ratio, K, Eta_P : Real) return F.Result;
   function Polytropic_Efficiency_From_Isentropic
     (Pressure_Ratio, K, Eta_S : Real) return F.Result;
   function Compression_Power
     (Work_Per_Mol, Molar_Flow : Real) return F.Result;
   function Compression_Power_Mass
     (Work_Per_Mol, Molar_Mass, Mass_Flow : Real) return F.Result;
end Ricemath_Nozzle_Pipeline;
