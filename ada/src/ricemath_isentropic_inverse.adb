--  Copyright (c) 2026 Kevin J. Rice
with Ricemath_Inverse_Support;

package body Ricemath_Isentropic_Inverse is
   package S is new Ricemath_Inverse_Support (Real, F);
   function Isentropic_Mach_From_Temperature_Ratio
     (Gamma, Ratio : Real) return F.Result
   is (S.Compute (Gamma, Ratio, S.Stagnation_Temperature));
   function Isentropic_Mach_From_Pressure_Ratio
     (Gamma, Ratio : Real) return F.Result
   is (S.Compute (Gamma, Ratio, S.Stagnation_Pressure));
   function Isentropic_Mach_From_Density_Ratio
     (Gamma, Ratio : Real) return F.Result
   is (S.Compute (Gamma, Ratio, S.Stagnation_Density));
   function Isentropic_Mach_From_Area_Ratio
     (Gamma, Ratio : Real; Branch : Ricemath_Fluid_Compressible.Regime)
      return F.Result
   is (S.Compute (Gamma, Ratio, S.Area, Branch));
end Ricemath_Isentropic_Inverse;
