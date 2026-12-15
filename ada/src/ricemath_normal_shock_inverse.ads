--  Copyright (c) 2026 Kevin J. Rice
with Ricemath_Fluid_Compressible; use Ricemath_Fluid_Compressible;

generic
   type Real is digits <>;
   with package F is new Ricemath_Fluid_Compressible.Numerics (Real);
package Ricemath_Normal_Shock_Inverse with SPARK_Mode => Off is
   --  IEEE arithmetic and elementary functions are outside SPARK proof.
   --  All inputs and results have no units. g = gamma, r = ratio.
   --  Invalid_Input: finite gamma > 1, then finite ratio or mach2 >= 0.
   --  No_Value: ratio outside the shock range or a nonfinite result.
   --  sqrt(1+(g+1)/(2*g)*(r-1)) from p2/p1.
   function Normal_Shock_Mach_From_Pressure_Ratio
     (Gamma, Ratio : Real) return F.Result;
   --  sqrt(2*r/(g+1-(g-1)*r)) from rho2/rho1.
   function Normal_Shock_Mach_From_Density_Ratio
     (Gamma, Ratio : Real) return F.Result;
   --  nb = 2*(g-1)^2+(r-1)*(g+1)^2.
   --  sqrt((nb+sqrt(nb^2+16*g*(g-1)^2))/(4*g*(g-1))).
   function Normal_Shock_Mach_From_Temperature_Ratio
     (Gamma, Ratio : Real) return F.Result;
   --  sqrt((2+(g-1)*M2^2)/(2*g*M2^2-(g-1))).
   function Normal_Shock_Mach_From_Downstream_Mach
     (Gamma, Mach2 : Real) return F.Result;
   --  Solve p02/p01 = r on [1, infinity). No_Convergence: step limit.
   function Normal_Shock_Mach_From_Total_Pressure_Ratio
     (Gamma, Ratio : Real) return F.Result;
end Ricemath_Normal_Shock_Inverse;
