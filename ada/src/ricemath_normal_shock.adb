--  Copyright (c) 2026 Kevin J. Rice

package body Ricemath_Normal_Shock is
   function Failure (Name, Reason : String) return F.Result
   is (False,
       Invalid_Input,
       Name'Length,
       Reason'Length,
       (Invalid_Input, Name'Length, Reason'Length, Reason, Name));
   function Compute (G, M : Real; Op : Positive) return F.Result;
   function Compute (G, M : Real; Op : Positive) return F.Result is
      D, C, R, W, A, B, Q, Y : Real;
      Large_64               : constant Long_Float := 1.0E6;
      Small_64               : constant Long_Float := 0.01;
      Four_64                : constant Long_Float := 4.0;
      Reason                 : constant String :=
        "the result is not a finite value of the type";
   begin
      if not F.Is_Finite (G) or else G <= 1.0 then
         return Failure ("gamma", "must be finite and greater than 1");
      elsif not F.Is_Finite (M) or else M < 1.0 then
         return Failure ("mach", "must be finite and at least 1");
      end if;
      D := G - 1.0;
      C := G + 1.0;
      R := 1.0 / (M * M);
      case Op is
         when 1      =>
            Y := F.Sqrt ((2.0 * R + D) / (2.0 * G - D * R));

         when 2      =>
            W := (M - 1.0) * (M + 1.0);
            Y := 1.0 + 2.0 * G / (G + 1.0) * W;

         when 3      =>
            Y := C / (D + 2.0 * R);

         when 4      =>
            A := 2.0 * G * M - D / M;
            B := (D + 2.0 * R) / (C * C);
            Y := (A * B) * M;

         when 5      =>
            W := (M - 1.0) * (M + 1.0);
            A :=
              (if M < Real (Large_64)
               then 2.0 * W / (2.0 + D * M * M)
               else 2.0 * (1.0 - R) / (2.0 * R + D));
            if D < Real (Small_64) and M < Real (Large_64) then
               Q := 2.0 * W * (G + R) / (C * C);
               Y := F.Exp (F.Ln_1p (A) - F.Ln_1p (D * Q) / D);
            else
               B := 2.0 * G * W / (G + 1.0);
               Y := F.Exp (G / D * F.Ln_1p (A) - F.Ln_1p (B) / D);
            end if;

         when others =>
            Q := (D + 2.0 * R) / (Real (Four_64) * G - 2.0 * D * R);
            B := (2.0 * G * M * M - D) / (G + 1.0);
            Y := F.Exp (G / D * F.Ln_1p (D * Q)) * B;
      end case;
      return
        (if F.Is_Finite (Y)
         then (True, No_Value, 0, 0, Y)
         else
           (False,
            No_Value,
            0,
            Reason'Length,
            (No_Value, 0, Reason'Length, Reason)));
   end Compute;
   function Normal_Shock_Mach (Gamma, Mach : Real) return F.Result
   is (Compute (Gamma, Mach, 1));
   function Normal_Shock_Pressure_Ratio (Gamma, Mach : Real) return F.Result
   is (Compute (Gamma, Mach, 2));
   function Normal_Shock_Density_Ratio (Gamma, Mach : Real) return F.Result
   is (Compute (Gamma, Mach, 3));
   function Normal_Shock_Temperature_Ratio (Gamma, Mach : Real) return F.Result
   is (Compute (Gamma, Mach, 4));
   function Normal_Shock_Total_Pressure_Ratio
     (Gamma, Mach : Real) return F.Result
   is (Compute (Gamma, Mach, 5));
   function Normal_Shock_Pitot_Ratio (Gamma, Mach : Real) return F.Result
   is (Compute (Gamma, Mach, 6));
end Ricemath_Normal_Shock;
