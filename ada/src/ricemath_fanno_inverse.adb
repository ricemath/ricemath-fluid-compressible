--  Copyright (c) 2026 Kevin J. Rice
with Ricemath_Inverse_Support;

package body Ricemath_Fanno_Inverse is
   package S is new Ricemath_Inverse_Support (Real, F);
   function Fanno_Mach_From_Friction_Parameter
     (Gamma, Value : Real; Branch : Ricemath_Fluid_Compressible.Regime)
      return F.Result
   is (S.Compute (Gamma, Value, S.Friction, Branch));
   function Fanno_Mach_From_Total_Pressure_Ratio
     (Gamma, Ratio : Real; Branch : Ricemath_Fluid_Compressible.Regime)
      return F.Result
   is (S.Compute (Gamma, Ratio, S.Total_Pressure, Branch));
   function Fanno_Mach_From_Temperature_Ratio
     (Gamma, Ratio : Real) return F.Result
   is (S.Compute (Gamma, Ratio, S.Temperature));
   function Fanno_Mach_From_Pressure_Ratio
     (Gamma, Ratio : Real) return F.Result
   is (S.Compute (Gamma, Ratio, S.Pressure));
end Ricemath_Fanno_Inverse;
