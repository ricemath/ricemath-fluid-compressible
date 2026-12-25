--  Copyright (c) 2026 Kevin J. Rice
with Ricemath_Fluid_Compressible; use Ricemath_Fluid_Compressible;

generic
   type Real is digits <>;
   with package F is new Ricemath_Fluid_Compressible.Numerics (Real);
package Ricemath_Fanno_Inverse with SPARK_Mode => Off is
   --  IEEE math is outside SPARK proof. All quantities have no units.
   --  Invalid_Input: gamma finite > 1, then ratio/value finite >= 0.
   --  No_Value: nonfinite root/range. No_Convergence: solver step limit.
   --  Solve 4*f*L*/D=value; Fanning f. Zero gives one on both branches.
   --  Supersonic No_Value: value >= (g+1)/(2*g)*ln((g+1)/(g-1))-1/g.
   function Fanno_Mach_From_Friction_Parameter
     (Gamma, Value : Real; Branch : Regime) return F.Result;
   --  Solve p0/p0* = A/A*; one gives one. No_Value: ratio < 1.
   function Fanno_Mach_From_Total_Pressure_Ratio
     (Gamma, Ratio : Real; Branch : Regime) return F.Result;
   --  c=(g+1)/2; M=sqrt((c/ratio-1)*2/(g-1)), T/T*. No_Value: 0 or >c.
   function Fanno_Mach_From_Temperature_Ratio
     (Gamma, Ratio : Real) return F.Result;
   --  M=sqrt(2*c/(r*r*(1+sqrt(1+2*(g-1)*c/(r*r))))), p/p*. No_Value: r=0.
   function Fanno_Mach_From_Pressure_Ratio
     (Gamma, Ratio : Real) return F.Result;
   --  Measured overloads: one measured number per input, in plain-call
   --  order. Without R the inputs are independent. The nominal value is the
   --  plain result. Std_dev errors name std_dev. Gradients come from
   --  extrapolated central differences of the plain call.
   function Fanno_Mach_From_Friction_Parameter
     (Gamma, Value : F.Measured; Branch : Regime) return F.Measured_Result;
   function Fanno_Mach_From_Friction_Parameter
     (Gamma, Value : F.Measured;
      Branch : Regime;
      R : F.Correlation) return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 2
       and then R'Length (2) = 2
       and then R'First (1) = 1
       and then R'First (2) = 1;
   function Fanno_Mach_From_Total_Pressure_Ratio
     (Gamma, Ratio : F.Measured; Branch : Regime) return F.Measured_Result;
   function Fanno_Mach_From_Total_Pressure_Ratio
     (Gamma, Ratio : F.Measured;
      Branch : Regime;
      R : F.Correlation) return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 2
       and then R'Length (2) = 2
       and then R'First (1) = 1
       and then R'First (2) = 1;
   function Fanno_Mach_From_Temperature_Ratio
     (Gamma, Ratio : F.Measured) return F.Measured_Result;
   function Fanno_Mach_From_Temperature_Ratio
     (Gamma, Ratio : F.Measured; R : F.Correlation) return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 2
       and then R'Length (2) = 2
       and then R'First (1) = 1
       and then R'First (2) = 1;
   function Fanno_Mach_From_Pressure_Ratio
     (Gamma, Ratio : F.Measured) return F.Measured_Result;
   function Fanno_Mach_From_Pressure_Ratio
     (Gamma, Ratio : F.Measured; R : F.Correlation) return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 2
       and then R'Length (2) = 2
       and then R'First (1) = 1
       and then R'First (2) = 1;
   --  Measured overloads: one measured number per input, in plain-call
   --  order. Without R the inputs are independent. The nominal value is the
   --  plain result. Std_dev errors name std_dev. Gradients come from
   --  extrapolated central differences of the plain call.
   function Fanno_Mach_From_Friction_Parameter
     (Gamma, Value : F.Measured; Branch : Regime) return F.Measured_Result;
   function Fanno_Mach_From_Friction_Parameter
     (Gamma, Value : F.Measured; Branch : Regime;
      R : F.Correlation) return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 2
       and then R'Length (2) = 2
       and then R'First (1) = 1
       and then R'First (2) = 1;
   function Fanno_Mach_From_Total_Pressure_Ratio
     (Gamma, Ratio : F.Measured; Branch : Regime) return F.Measured_Result;
   function Fanno_Mach_From_Total_Pressure_Ratio
     (Gamma, Ratio : F.Measured; Branch : Regime;
      R : F.Correlation) return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 2
       and then R'Length (2) = 2
       and then R'First (1) = 1
       and then R'First (2) = 1;
   function Fanno_Mach_From_Temperature_Ratio
     (Gamma, Ratio : F.Measured) return F.Measured_Result;
   function Fanno_Mach_From_Temperature_Ratio
     (Gamma, Ratio : F.Measured; R : F.Correlation) return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 2
       and then R'Length (2) = 2
       and then R'First (1) = 1
       and then R'First (2) = 1;
   function Fanno_Mach_From_Pressure_Ratio
     (Gamma, Ratio : F.Measured) return F.Measured_Result;
   function Fanno_Mach_From_Pressure_Ratio
     (Gamma, Ratio : F.Measured; R : F.Correlation) return F.Measured_Result
   with
     Pre =>
       R'Length (1) = 2
       and then R'Length (2) = 2
       and then R'First (1) = 1
       and then R'First (2) = 1;
end Ricemath_Fanno_Inverse;
