--  Copyright (c) 2026 Kevin J. Rice
with Ricemath_Fluid_Compressible; use Ricemath_Fluid_Compressible;

generic
   type Real is digits <>;
   with package F is new Ricemath_Fluid_Compressible.Numerics (Real);
package Ricemath_Pipe_Flow with SPARK_Mode => Off is
   --  Gas flow in a long pipe of constant diameter. SI units: pressure in
   --  Pa, temperature in K, gas constant in J/(kg K), length and diameter in
   --  m, mass flux in kg/(m^2 s), mass flow in kg/s. Friction_Factor is the
   --  Darcy factor. Loss is the loss number f*L/D. IEEE arithmetic is
   --  outside SPARK proof.
   type Isothermal_Flow is record
      Mass_Flux       : Real;
      Outlet_Pressure : Real;
      Choked          : Boolean;
   end record;
   type Isothermal_Result
     (Ok                         : Boolean;
      Kind                       : Error_Kind;
      Name_Length, Reason_Length : Text_Length)
   is record
      case Ok is
         when True =>
            Value : Isothermal_Flow;

         when False =>
            Failure : Error (Kind, Name_Length, Reason_Length);
      end case;
   end record;
   type Adiabatic_Flow is record
      Mass_Flux       : Real;
      Mach1, Mach2    : Real;
      Temperature2    : Real;
      Outlet_Pressure : Real;
      Choked          : Boolean;
   end record;
   type Adiabatic_Result
     (Ok                         : Boolean;
      Kind                       : Error_Kind;
      Name_Length, Reason_Length : Text_Length)
   is record
      case Ok is
         when True =>
            Value : Adiabatic_Flow;

         when False =>
            Failure : Error (Kind, Name_Length, Reason_Length);
      end case;
   end record;
   --  p1/p2* of the choked isothermal flow; at least 1.
   --  Invalid_Input: loss finite and at least 0.
   function Isothermal_Choke_Pressure_Ratio (Loss : Real) return F.Result;
   --  Mass flux for inlet pressure P1 and outlet pressure P2. Below the
   --  choke pressure the flow is choked and Outlet_Pressure is p2*.
   --  Invalid_Input: p1, p2, temperature, gas_constant, friction_factor,
   --  length, diameter finite and > 0, in this order; p2 at most p1.
   --  No_Value: the result is not finite.
   function Isothermal_Mass_Flux
     (P1, P2, Temperature, Gas_Constant, Friction_Factor, Length, Diameter :
        Real) return Isothermal_Result;
   --  Outlet pressure for inlet pressure P1 and a mass flux at least 0.
   --  No_Value: the mass flux is above the choked maximum.
   function Isothermal_Outlet_Pressure
     (P1,
      Mass_Flux,
      Temperature,
      Gas_Constant,
      Friction_Factor,
      Length,
      Diameter : Real) return F.Result;
   --  Inlet pressure for outlet pressure P2 and a mass flux at least 0.
   --  No_Value: the outlet velocity would be above sqrt(R*T).
   function Isothermal_Inlet_Pressure
     (P2,
      Mass_Flux,
      Temperature,
      Gas_Constant,
      Friction_Factor,
      Length,
      Diameter : Real) return F.Result;
   --  Subsonic adiabatic (Fanno) flow. Invalid_Input: gamma finite > 1,
   --  then p1, t1, p2, gas_constant, loss finite and > 0; p2 at most p1.
   --  When P2 is at or below the choke limit, Choked is true, Mach2 is one
   --  and Outlet_Pressure is the limit.
   function Adiabatic_Mass_Flux
     (Gamma, P1, T1, P2, Gas_Constant, Loss : Real) return Adiabatic_Result;
   --  Volume flow m*R*T_ref/p_ref of an ideal gas. Invalid_Input:
   --  mass_flow finite and at least 0; the others finite and > 0.
   function Volumetric_Flow_At_Reference
     (Mass_Flow, Gas_Constant, Reference_Pressure, Reference_Temperature :
        Real) return F.Result;
end Ricemath_Pipe_Flow;
