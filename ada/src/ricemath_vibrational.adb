--  Copyright (c) 2026 Kevin J. Rice
with Ricemath_Fanno;

with Ricemath_Uncertainty;

package body Ricemath_Vibrational is
   package U is new Ricemath_Uncertainty (Real, F);
   package Shared is new Ricemath_Fanno (Real, F);
   function Cp (Gamma, Theta_V, Temperature : Real) return Real;
   function Cp (Gamma, Theta_V, Temperature : Real) return Real is
      X     : constant Real := Theta_V / Temperature;
      Ratio : constant Real := X / (-F.Exp_M1 (-X));
   begin
      return Gamma / (Gamma - 1.0) + Ratio * Ratio * F.Exp (-X);
   end Cp;
   function Enthalpy (Gamma, Theta_V, Temperature : Real) return Real;
   function Enthalpy (Gamma, Theta_V, Temperature : Real) return Real is
      X    : constant Real := Theta_V / Temperature;
      Rest : constant Real := -F.Exp_M1 (-X);
   begin
      return Gamma / (Gamma - 1.0) * Temperature + Theta_V * F.Exp (-X) / Rest;
   end Enthalpy;
   function Entropy (Gamma, Theta_V, Temperature : Real) return Real;
   function Entropy (Gamma, Theta_V, Temperature : Real) return Real is
      X    : constant Real := Theta_V / Temperature;
      Rest : constant Real := -F.Exp_M1 (-X);
   begin
      return
        Gamma
        / (Gamma - 1.0)
        * F.Ln (Temperature)
        + X * F.Exp (-X) / Rest
        - F.Ln (Rest);
   end Entropy;
   function Positive (Name : String; X : Real) return F.Result
   is (if not F.Is_Finite (X) or else X <= 0.0
       then Shared.Invalid (Name, "must be finite and greater than 0")
       else Shared.Value (0.0));
   function Gas (Gamma, Theta_V : Real) return F.Result
   is (if not F.Is_Finite (Gamma) or else Gamma <= 1.0
       then Shared.Invalid ("gamma", "must be finite and greater than 1")
       else Positive ("value", Theta_V));
   function Missing (Reason : String) return Shock_Result
   is (False,
       No_Value,
       0,
       Reason'Length,
       (No_Value, 0, Reason'Length, Reason));
   function Failed (Item : F.Result) return Shock_Result;
   function Failed (Item : F.Result) return Shock_Result is
   begin
      if not Item.Ok then
         return
           (False,
            Item.Kind,
            Item.Name_Length,
            Item.Reason_Length,
            Item.Failure);
      end if;
      return Missing ("the result is not a finite value of the type");
   end Failed;
   function Vibrational_Gamma
     (Gamma, Theta_V, Temperature : Real) return F.Result
   is
      Checked : constant F.Result := Gas (Gamma, Theta_V);
      Heat    : Real;
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      Checked_Temperature :
      declare
         Hot : constant F.Result := Positive ("value", Temperature);
      begin
         if not Hot.Ok then
            return Hot;
         end if;
      end Checked_Temperature;
      Heat := Cp (Gamma, Theta_V, Temperature);
      return Shared.Value (Heat / (Heat - 1.0));
   end Vibrational_Gamma;
   function States (Gamma, Theta_V, Total, Static : Real) return F.Result;
   function States (Gamma, Theta_V, Total, Static : Real) return F.Result is
      Checked : constant F.Result := Gas (Gamma, Theta_V);
      Hot_1   : constant F.Result := Positive ("value", Total);
      Hot_2   : constant F.Result := Positive ("value", Static);
   begin
      if not Checked.Ok then
         return Checked;
      elsif not Hot_1.Ok then
         return Hot_1;
      elsif not Hot_2.Ok then
         return Hot_2;
      elsif Static > Total then
         return
           Shared.Invalid
             ("value", "static temperature is above the total temperature");
      end if;
      return Checked;
   end States;
   function Vibrational_Isentropic_Mach
     (Gamma, Theta_V, Total_Temperature, Temperature : Real) return F.Result
   is
      Checked    : constant F.Result :=
        States (Gamma, Theta_V, Total_Temperature, Temperature);
      Heat, Drop : Real;
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      Heat := Cp (Gamma, Theta_V, Temperature);
      Drop :=
        Enthalpy (Gamma, Theta_V, Total_Temperature)
        - Enthalpy (Gamma, Theta_V, Temperature);
      return
        Shared.Value
          (F.Sqrt (2.0 * Drop / (Heat / (Heat - 1.0) * Temperature)));
   end Vibrational_Isentropic_Mach;
   function Vibrational_Isentropic_Pressure_Ratio
     (Gamma, Theta_V, Total_Temperature, Temperature : Real) return F.Result
   is
      Checked : constant F.Result :=
        States (Gamma, Theta_V, Total_Temperature, Temperature);
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      return
        Shared.Value
          (F.Exp
             (Entropy (Gamma, Theta_V, Total_Temperature)
              - Entropy (Gamma, Theta_V, Temperature)));
   end Vibrational_Isentropic_Pressure_Ratio;
   function Vibrational_Normal_Shock
     (Gamma, Theta_V, Mach, Temperature : Real) return Shock_Result
   is
      Checked                                                    :
        constant F.Result := Gas (Gamma, Theta_V);
      Hot                                                        :
        constant F.Result := Positive ("value", Temperature);
      Heat, Speed, H1, Low, High, E, T, Rise, Residual, Pressure : Real;
   begin
      if not Checked.Ok then
         return Failed (Checked);
      end if;
      if not F.Is_Finite (Mach) or else Mach < 1.0 then
         return
           Failed (Shared.Invalid ("mach", "must be finite and at least 1"));
      end if;
      if not Hot.Ok then
         return Failed (Hot);
      elsif Mach <= 1.0 then
         return (True, No_Value, 0, 0, (1.0, 1.0, 1.0));
      end if;
      Heat := Cp (Gamma, Theta_V, Temperature);
      Speed := Heat / (Heat - 1.0) * Mach * Mach;
      H1 := Enthalpy (Gamma, Theta_V, Temperature);
      Low := 0.0;
      High := 1.0;
      for K in 1 .. F.Mantissa_Digits loop
         E := 0.5 * (Low + High);
         T := (1.0 + Speed * (1.0 - E)) * E;
         if T > 0.0 then
            Rise := Enthalpy (Gamma, Theta_V, Temperature * T) - H1;
         else
            Rise := -H1;
         end if;
         Residual := Rise - 0.5 * Speed * Temperature * (1.0 - E) * (1.0 + E);
         if Residual < 0.0 then
            Low := E;
         else
            High := E;
         end if;
      end loop;
      E := 0.5 * (Low + High);
      Pressure := 1.0 + Speed * (1.0 - E);
      if not F.Is_Finite (Pressure)
        or else not F.Is_Finite (1.0 / E)
        or else not F.Is_Finite (Pressure * E)
      then
         return Missing ("the result is not a finite value of the type");
      end if;
      return (True, No_Value, 0, 0, (Pressure, 1.0 / E, Pressure * E));
   end Vibrational_Normal_Shock;
   No_R : constant F.Correlation (1 .. 0, 1 .. 0) :=
     [others => [others => F.Zero]];

   function Vibrational_Gamma
     (Gamma, Theta_V, Temperature : F.Measured) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Vibrational_Gamma (V (1), V (2), V (3)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Theta_V.Value, Temperature.Value],
           [Gamma.Std_Dev, Theta_V.Std_Dev, Temperature.Std_Dev],
           [1.0, 0.0, 0.0],
           "gamma,theta_v,temperature",
           No_R);
   end Vibrational_Gamma;

   function Vibrational_Gamma
     (Gamma, Theta_V, Temperature : F.Measured; R : F.Correlation)
      return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Vibrational_Gamma (V (1), V (2), V (3)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Theta_V.Value, Temperature.Value],
           [Gamma.Std_Dev, Theta_V.Std_Dev, Temperature.Std_Dev],
           [1.0, 0.0, 0.0],
           "gamma,theta_v,temperature",
           R);
   end Vibrational_Gamma;

   function Vibrational_Isentropic_Mach
     (Gamma, Theta_V, Total_Temperature, Temperature : F.Measured)
      return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Vibrational_Isentropic_Mach (V (1), V (2), V (3), V (4)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value,
            Theta_V.Value,
            Total_Temperature.Value,
            Temperature.Value],
           [Gamma.Std_Dev,
            Theta_V.Std_Dev,
            Total_Temperature.Std_Dev,
            Temperature.Std_Dev],
           [1.0, 0.0, 0.0, 0.0],
           "gamma,theta_v,total_temp,temperature",
           No_R);
   end Vibrational_Isentropic_Mach;

   function Vibrational_Isentropic_Mach
     (Gamma, Theta_V, Total_Temperature, Temperature : F.Measured;
      R                                              : F.Correlation)
      return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Vibrational_Isentropic_Mach (V (1), V (2), V (3), V (4)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value,
            Theta_V.Value,
            Total_Temperature.Value,
            Temperature.Value],
           [Gamma.Std_Dev,
            Theta_V.Std_Dev,
            Total_Temperature.Std_Dev,
            Temperature.Std_Dev],
           [1.0, 0.0, 0.0, 0.0],
           "gamma,theta_v,total_temp,temperature",
           R);
   end Vibrational_Isentropic_Mach;

   function Vibrational_Isentropic_Pressure_Ratio
     (Gamma, Theta_V, Total_Temperature, Temperature : F.Measured)
      return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Vibrational_Isentropic_Pressure_Ratio (V (1), V (2), V (3), V (4)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value,
            Theta_V.Value,
            Total_Temperature.Value,
            Temperature.Value],
           [Gamma.Std_Dev,
            Theta_V.Std_Dev,
            Total_Temperature.Std_Dev,
            Temperature.Std_Dev],
           [1.0, 0.0, 0.0, 0.0],
           "gamma,theta_v,total_temp,temperature",
           No_R);
   end Vibrational_Isentropic_Pressure_Ratio;

   function Vibrational_Isentropic_Pressure_Ratio
     (Gamma, Theta_V, Total_Temperature, Temperature : F.Measured;
      R                                              : F.Correlation)
      return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Vibrational_Isentropic_Pressure_Ratio (V (1), V (2), V (3), V (4)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value,
            Theta_V.Value,
            Total_Temperature.Value,
            Temperature.Value],
           [Gamma.Std_Dev,
            Theta_V.Std_Dev,
            Total_Temperature.Std_Dev,
            Temperature.Std_Dev],
           [1.0, 0.0, 0.0, 0.0],
           "gamma,theta_v,total_temp,temperature",
           R);
   end Vibrational_Isentropic_Pressure_Ratio;

   function Vibrational_Normal_Shock
     (Gamma, Theta_V, Mach, Temperature : F.Measured)
      return F.Measured_Set_Result
   is
      function Plain_Call
        (V : F.Gradient; K : Standard.Positive) return F.Result;
      function Plain_Call
        (V : F.Gradient; K : Standard.Positive) return F.Result
      is
         P : constant Shock_Result :=
           Vibrational_Normal_Shock (V (1), V (2), V (3), V (4));
      begin
         if not P.Ok then
            return (False, P.Kind, P.Name_Length, P.Reason_Length, P.Failure);
         end if;
         return
           (True,
            No_Value,
            0,
            0,
            (case K is
               when 1      => P.Value.Pressure_Ratio,
               when 2      => P.Value.Density_Ratio,
               when others => P.Value.Temperature_Ratio));
      end Plain_Call;
      function Run is new U.Numeric_Set (3, Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Theta_V.Value, Mach.Value, Temperature.Value],
           [Gamma.Std_Dev, Theta_V.Std_Dev, Mach.Std_Dev, Temperature.Std_Dev],
           [1.0, 0.0, 1.0, 0.0],
           "gamma,theta_v,mach,temperature",
           No_R);
   end Vibrational_Normal_Shock;

   function Vibrational_Normal_Shock
     (Gamma, Theta_V, Mach, Temperature : F.Measured; R : F.Correlation)
      return F.Measured_Set_Result
   is
      function Plain_Call
        (V : F.Gradient; K : Standard.Positive) return F.Result;
      function Plain_Call
        (V : F.Gradient; K : Standard.Positive) return F.Result
      is
         P : constant Shock_Result :=
           Vibrational_Normal_Shock (V (1), V (2), V (3), V (4));
      begin
         if not P.Ok then
            return (False, P.Kind, P.Name_Length, P.Reason_Length, P.Failure);
         end if;
         return
           (True,
            No_Value,
            0,
            0,
            (case K is
               when 1      => P.Value.Pressure_Ratio,
               when 2      => P.Value.Density_Ratio,
               when others => P.Value.Temperature_Ratio));
      end Plain_Call;
      function Run is new U.Numeric_Set (3, Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Theta_V.Value, Mach.Value, Temperature.Value],
           [Gamma.Std_Dev, Theta_V.Std_Dev, Mach.Std_Dev, Temperature.Std_Dev],
           [1.0, 0.0, 1.0, 0.0],
           "gamma,theta_v,mach,temperature",
           R);
   end Vibrational_Normal_Shock;

end Ricemath_Vibrational;
