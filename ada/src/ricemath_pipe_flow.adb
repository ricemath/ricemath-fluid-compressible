--  Copyright (c) 2026 Kevin J. Rice
with Ricemath_Fanno;
with Ricemath_Fanno_Inverse;

package body Ricemath_Pipe_Flow is
   package Core is new Ricemath_Fanno (Real, F);
   package Inv is new Ricemath_Fanno_Inverse (Real, F);

   function Missing_Iso (Reason : String) return Isothermal_Result
   is (False,
       No_Value,
       0,
       Reason'Length,
       (No_Value, 0, Reason'Length, Reason));
   function Failed_Iso (Item : F.Result) return Isothermal_Result;
   function Failed_Iso (Item : F.Result) return Isothermal_Result is
   begin
      if Item.Ok then
         return Missing_Iso ("the result is not a finite value of the type");
      end if;
      return
        (False,
         Item.Kind,
         Item.Name_Length,
         Item.Reason_Length,
         Item.Failure);
   end Failed_Iso;
   function Failed_Adi (Item : F.Result) return Adiabatic_Result;
   function Failed_Adi (Item : F.Result) return Adiabatic_Result is
      Reason : constant String := "the result is not a finite value";
   begin
      if Item.Ok then
         return
           (False,
            No_Value,
            0,
            Reason'Length,
            (No_Value, 0, Reason'Length, Reason));
      end if;
      return
        (False,
         Item.Kind,
         Item.Name_Length,
         Item.Reason_Length,
         Item.Failure);
   end Failed_Adi;

   function Positive_Input (Name : String; X : Real) return F.Result
   is (if not F.Is_Finite (X) or else X <= F.Zero
       then Core.Invalid (Name, "must be finite and greater than 0")
       else Core.Value (F.Zero));
   function Non_Negative_Input (Name : String; X : Real) return F.Result
   is (if not F.Is_Finite (X) or else X < F.Zero
       then Core.Invalid (Name, "must be finite and at least 0")
       else Core.Value (F.Zero));
   function Order_Input (P1, P2 : Real) return F.Result
   is (if P2 > P1
       then Core.Invalid ("p2", "must not exceed p1")
       else Core.Value (F.Zero));

   --  The first failed check of a list, or the last one when all pass.
   function First_Failure (A, B : F.Result) return F.Result
   is (if A.Ok then B else A);
   function First_Failure (A, B, C : F.Result) return F.Result
   is (First_Failure (A, First_Failure (B, C)));
   function First_Failure (A, B, C, D : F.Result) return F.Result
   is (First_Failure (A, First_Failure (B, C, D)));
   function First_Failure
     (A, B, C, D, E, G, H : F.Result) return F.Result
   is (First_Failure (A, First_Failure (B, C, D, E), First_Failure (G, H)));

   generic
      with function Evaluate (X : Real) return F.Result;
   function Bisect (Lo_In, Hi_In : Real; Lo_Negative : Boolean)
      return F.Result;
   function Bisect (Lo_In, Hi_In : Real; Lo_Negative : Boolean)
      return F.Result
   is
      Lo  : Real := Lo_In;
      Hi  : Real := Hi_In;
      Mid : Real;
   begin
      for Step in 1 .. 400 loop
         Mid := Lo + (Hi - Lo) * F.Half;
         exit when Mid <= Lo or else Mid >= Hi;
         declare
            Y : constant F.Result := Evaluate (Mid);
         begin
            if not Y.Ok then
               return Y;
            end if;
            if (Y.Value < F.Zero) = Lo_Negative then
               Lo := Mid;
            else
               Hi := Mid;
            end if;
         end;
      end loop;
      return Core.Value (Lo + (Hi - Lo) * F.Half);
   end Bisect;

   function Loss_Number (Ff, L, D : Real) return F.Result;
   function Loss_Number (Ff, L, D : Real) return F.Result is
      Checked : constant F.Result :=
        First_Failure
          (Positive_Input ("friction_factor", Ff),
            Positive_Input ("length", L),
            Positive_Input ("diameter", D));
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      return Core.Value (Ff * L / D);
   end Loss_Number;

   function Choke_S (N : Real) return Real;
   function Choke_S (N : Real) return Real is
      function Residual (X : Real) return F.Result
      is (Core.Value (X * (X + F.Two) - F.Two * F.Ln_1p (X) - N));
      function Solve is new Bisect (Residual);
   begin
      if N = F.Zero then
         return F.Zero;
      end if;
      declare
         Root : constant F.Result := Solve (F.Zero, F.Sqrt (N), True);
      begin
         return (if Root.Ok then Root.Value else F.Zero);
      end;
   end Choke_S;

   function Isothermal_Choke_Pressure_Ratio (Loss : Real) return F.Result is
      Checked : constant F.Result := Non_Negative_Input ("loss", Loss);
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      return Core.Value (F.One + Choke_S (Loss));
   end Isothermal_Choke_Pressure_Ratio;

   function Check_Isothermal
     (Temperature, Gas_Constant : Real) return F.Result
   is (First_Failure
          (Positive_Input ("temperature", Temperature),
          Positive_Input ("gas_constant", Gas_Constant)));

   function Isothermal_Mass_Flux
     (P1, P2, Temperature, Gas_Constant, Friction_Factor, Length, Diameter
        : Real)
      return Isothermal_Result
   is
      Checked : constant F.Result :=
        First_Failure
          (Positive_Input ("p1", P1),
            Positive_Input ("p2", P2),
            Order_Input (P1, P2),
            Check_Isothermal (Temperature, Gas_Constant));
      N       : constant F.Result :=
        (if Checked.Ok
         then Loss_Number (Friction_Factor, Length, Diameter)
         else Checked);
   begin
      if not N.Ok then
         return Failed_Iso (N);
      end if;
      declare
         RT      : constant Real := Gas_Constant * Temperature;
         P2_Star : constant Real := P1 / (F.One + Choke_S (N.Value));
         Flux    : Real := F.Zero;
      begin
         if P2 < P2_Star then
            declare
               G : constant F.Result := Core.Value (P2_Star / F.Sqrt (RT));
            begin
               if not G.Ok then
                  return Failed_Iso (G);
               end if;
               return (True, No_Value, 0, 0, (G.Value, P2_Star, True));
            end;
         end if;
         if P2 /= P1 then
            Flux :=
              F.Sqrt
                ((P1 - P2) * (P1 + P2)
                 / (RT * (N.Value + F.Two * F.Ln_1p ((P1 - P2) / P2))));
         end if;
         declare
            G : constant F.Result := Core.Value (Flux);
         begin
            if not G.Ok then
               return Failed_Iso (G);
            end if;
            return (True, No_Value, 0, 0, (G.Value, P2, False));
         end;
      end;
   end Isothermal_Mass_Flux;

   function Isothermal_Outlet_Pressure
     (P1, Mass_Flux, Temperature, Gas_Constant, Friction_Factor, Length,
      Diameter : Real) return F.Result
   is
      Checked : constant F.Result :=
        First_Failure
          (Positive_Input ("p1", P1),
            Non_Negative_Input ("mass_flux", Mass_Flux),
            Check_Isothermal (Temperature, Gas_Constant));
      N       : constant F.Result :=
        (if Checked.Ok
         then Loss_Number (Friction_Factor, Length, Diameter)
         else Checked);
   begin
      if not N.Ok then
         return N;
      end if;
      declare
         RT     : constant Real := Gas_Constant * Temperature;
         X_Star : constant Real := F.One / (F.One + Choke_S (N.Value));
         B      : constant Real := Mass_Flux * Mass_Flux * RT / (P1 * P1);
         function Psi (X : Real) return F.Result
         is (Core.Value
               ((F.One - X) * (F.One + X)
                - B * (N.Value - F.Two * F.Ln (X))));
         function Solve is new Bisect (Psi);
         Reason : constant String :=
           "the mass flux is above the choked maximum for this inlet "
           & "pressure";
      begin
         if Mass_Flux = F.Zero then
            return Core.Value (P1);
         elsif B > X_Star * X_Star then
            return
              (False,
               No_Value,
               0,
               Reason'Length,
               (No_Value, 0, Reason'Length, Reason));
         end if;
         declare
            X : constant F.Result := Solve (X_Star, F.One, False);
         begin
            if not X.Ok then
               return X;
            end if;
            return Core.Value (P1 * X.Value);
         end;
      end;
   end Isothermal_Outlet_Pressure;

   function Isothermal_Inlet_Pressure
     (P2, Mass_Flux, Temperature, Gas_Constant, Friction_Factor, Length,
      Diameter : Real) return F.Result
   is
      Checked : constant F.Result :=
        First_Failure
          (Positive_Input ("p2", P2),
            Non_Negative_Input ("mass_flux", Mass_Flux),
            Check_Isothermal (Temperature, Gas_Constant));
      N       : constant F.Result :=
        (if Checked.Ok
         then Loss_Number (Friction_Factor, Length, Diameter)
         else Checked);
   begin
      if not N.Ok then
         return N;
      end if;
      declare
         RT     : constant Real := Gas_Constant * Temperature;
         A      : constant Real := Mass_Flux * Mass_Flux * RT / (P2 * P2);
         function Phi (S : Real) return F.Result
         is (Core.Value
               (S * (S + F.Two) - A * (N.Value + F.Two * F.Ln_1p (S))));
         function Solve is new Bisect (Phi);
         Reason : constant String :=
           "the outlet velocity would be above sqrt(R T)";
      begin
         if Mass_Flux = F.Zero then
            return Core.Value (P2);
         elsif A > F.One then
            return
              (False,
               No_Value,
               0,
               Reason'Length,
               (No_Value, 0, Reason'Length, Reason));
         end if;
         declare
            S : constant F.Result :=
              Solve (F.Zero, F.Sqrt (A * N.Value), True);
         begin
            if not S.Ok then
               return S;
            end if;
            return Core.Value (P2 * (F.One + S.Value));
         end;
      end;
   end Isothermal_Inlet_Pressure;

   function Adiabatic_Mass_Flux
     (Gamma, P1, T1, P2, Gas_Constant, Loss : Real) return Adiabatic_Result
   is
      Gamma_Check : constant F.Result :=
        (if not F.Is_Finite (Gamma) or else Gamma <= F.One
         then Core.Invalid ("gamma", "must be finite and greater than 1")
         else Core.Value (F.Zero));
      Checked     : constant F.Result :=
        First_Failure
          (Gamma_Check,
            Positive_Input ("p1", P1),
            Positive_Input ("t1", T1),
            Positive_Input ("p2", P2),
            Order_Input (P1, P2),
            Positive_Input ("gas_constant", Gas_Constant),
            Positive_Input ("loss", Loss));
   begin
      if not Checked.Ok then
         return Failed_Adi (Checked);
      elsif P2 = P1 then
         return
           (True,
            No_Value,
            0,
            0,
            (F.Zero, F.Zero, F.Zero, T1, P1, False));
      end if;
      declare
         Factor : constant Real := F.Sqrt (Gamma / (Gas_Constant * T1));
         M_Ch   : constant F.Result :=
           Inv.Fanno_Mach_From_Friction_Parameter (Gamma, Loss, Subsonic);
      begin
         if not M_Ch.Ok then
            return Failed_Adi (M_Ch);
         end if;
         declare
            Choke_P : constant F.Result :=
              Core.Fanno_Pressure_Ratio (Gamma, M_Ch.Value);
            Choke_T : constant F.Result :=
              Core.Fanno_Temperature_Ratio (Gamma, M_Ch.Value);
         begin
            if not Choke_P.Ok then
               return Failed_Adi (Choke_P);
            elsif not Choke_T.Ok then
               return Failed_Adi (Choke_T);
            end if;
            declare
               RC     : constant Real := F.One / Choke_P.Value;
               Target : constant Real := P2 / P1;
               function Outlet (M1 : Real) return F.Result;
               function Outlet (M1 : Real) return F.Result is
                  Fp : constant F.Result :=
                    Core.Fanno_Friction_Parameter (Gamma, M1);
               begin
                  if not Fp.Ok then
                     return Fp;
                  end if;
                  return
                    Inv.Fanno_Mach_From_Friction_Parameter
                      (Gamma, F.Maximum (Fp.Value - Loss, F.Zero), Subsonic);
               end Outlet;
               function Residual (M1 : Real) return F.Result;
               function Residual (M1 : Real) return F.Result is
                  M2 : constant F.Result := Outlet (M1);
               begin
                  if not M2.Ok then
                     return M2;
                  end if;
                  declare
                     A : constant F.Result :=
                       Core.Fanno_Pressure_Ratio (Gamma, M2.Value);
                     B : constant F.Result :=
                       Core.Fanno_Pressure_Ratio (Gamma, M1);
                  begin
                     if not A.Ok then
                        return A;
                     elsif not B.Ok then
                        return B;
                     end if;
                     return Core.Value (A.Value / B.Value - Target);
                  end;
               end Residual;
               function Solve is new Bisect (Residual);
            begin
               if P2 / P1 <= RC then
                  declare
                     G  : constant F.Result :=
                       Core.Value (P1 * M_Ch.Value * Factor);
                     T2 : constant F.Result :=
                       Core.Value (T1 / Choke_T.Value);
                  begin
                     if not G.Ok then
                        return Failed_Adi (G);
                     elsif not T2.Ok then
                        return Failed_Adi (T2);
                     end if;
                     return
                       (True,
                        No_Value,
                        0,
                        0,
                        (G.Value, M_Ch.Value, F.One, T2.Value, P1 * RC,
                         True));
                  end;
               end if;
               declare
                  M1 : constant F.Result := Solve (F.Zero, M_Ch.Value, False);
               begin
                  if not M1.Ok then
                     return Failed_Adi (M1);
                  end if;
                  declare
                     M2 : constant F.Result := Outlet (M1.Value);
                  begin
                     if not M2.Ok then
                        return Failed_Adi (M2);
                     end if;
                     declare
                        Ta : constant F.Result :=
                          Core.Fanno_Temperature_Ratio (Gamma, M2.Value);
                        Tb : constant F.Result :=
                          Core.Fanno_Temperature_Ratio (Gamma, M1.Value);
                        G  : constant F.Result :=
                          Core.Value (P1 * M1.Value * Factor);
                     begin
                        if not G.Ok then
                           return Failed_Adi (G);
                        elsif not Ta.Ok then
                           return Failed_Adi (Ta);
                        elsif not Tb.Ok then
                           return Failed_Adi (Tb);
                        end if;
                        declare
                           T2 : constant F.Result :=
                             Core.Value (T1 * Ta.Value / Tb.Value);
                        begin
                           if not T2.Ok then
                              return Failed_Adi (T2);
                           end if;
                           return
                             (True,
                              No_Value,
                              0,
                              0,
                              (G.Value, M1.Value, M2.Value, T2.Value, P2,
                               False));
                        end;
                     end;
                  end;
               end;
            end;
         end;
      end;
   end Adiabatic_Mass_Flux;

   function Volumetric_Flow_At_Reference
     (Mass_Flow, Gas_Constant, Reference_Pressure, Reference_Temperature
        : Real)
      return F.Result
   is
      Checked : constant F.Result :=
        First_Failure
          (Non_Negative_Input ("mass_flow", Mass_Flow),
            Positive_Input ("gas_constant", Gas_Constant),
            Positive_Input ("reference_pressure", Reference_Pressure),
            Positive_Input ("reference_temperature", Reference_Temperature));
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      return
        Core.Value
          (Mass_Flow * Gas_Constant * Reference_Temperature
           / Reference_Pressure);
   end Volumetric_Flow_At_Reference;
end Ricemath_Pipe_Flow;
