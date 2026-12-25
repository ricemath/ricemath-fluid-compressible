--  Copyright (c) 2026 Kevin J. Rice
with Ricemath_Fanno;
with Ricemath_Rayleigh;

with Ricemath_Uncertainty;

package body Ricemath_Rayleigh_Inverse is
   package U is new Ricemath_Uncertainty (Real, F);
   package S is new Ricemath_Fanno (Real, F);
   package R is new Ricemath_Rayleigh (Real, F);
   function Inputs (Gamma, Ratio : Real) return F.Result;
   function Failure (Reason : String) return F.Result;
   function Split (X : Real) return DD;
   function DD_Add (X, Y : DD) return DD;
   function DD_Sub (X, Y : DD) return DD;
   function DD_Ln2 return DD;
   function Inputs (Gamma, Ratio : Real) return F.Result
   is (if not F.Is_Finite (Gamma) or else Gamma <= F.One
       then S.Invalid ("gamma", "must be finite and greater than 1")
       elsif not F.Is_Finite (Ratio) or else Ratio < F.Zero
       then S.Invalid ("ratio", "must be finite and at least 0")
       else (True, No_Value, 0, 0, F.Zero));
   function Failure (Reason : String) return F.Result
   is (False,
       No_Value,
       0,
       Reason'Length,
       (No_Value, 0, Reason'Length, Reason));
   function Two_Sum (A, B : Real) return DD is
      Sum : constant Real := A + B;
      V   : constant Real := Sum - A;
   begin
      return (Sum, (A - (Sum - V)) + (B - V));
   end Two_Sum;
   function Split (X : Real) return DD is
      Factor : constant Real :=
        (if Real'Machine_Mantissa > 30 then 134_217_729.0 else 4_097.0);
      C      : constant Real := Factor * X;
      Hi     : constant Real := C - (C - X);
   begin
      return (Hi, X - Hi);
   end Split;
   function Two_Prod (A, B : Real) return DD is
      P  : constant Real := A * B;
      Ah : constant DD := Split (A);
      Bh : constant DD := Split (B);
   begin
      return
        (P,
         ((Ah.Hi * Bh.Hi - P) + Ah.Hi * Bh.Lo + Ah.Lo * Bh.Hi)
         + Ah.Lo * Bh.Lo);
   end Two_Prod;
   function DD_Add (X, Y : DD) return DD is
      Sum : DD := Two_Sum (X.Hi, Y.Hi);
   begin
      Sum.Lo := Sum.Lo + (X.Lo + Y.Lo);
      return Two_Sum (Sum.Hi, Sum.Lo);
   end DD_Add;
   function DD_Sub (X, Y : DD) return DD
   is (DD_Add (X, (-Y.Hi, -Y.Lo)));
   function DD_Mul (X, Y : DD) return DD is
      Product : DD := Two_Prod (X.Hi, Y.Hi);
   begin
      Product.Lo := Product.Lo + (X.Hi * Y.Lo + X.Lo * Y.Hi);
      return Two_Sum (Product.Hi, Product.Lo);
   end DD_Mul;
   function DD_Div (X, Y : DD) return DD is
      Q : constant Real := X.Hi / Y.Hi;
      E : constant DD := DD_Sub (X, DD_Mul ((Q, F.Zero), Y));
   begin
      return Two_Sum (Q, E.Hi / Y.Hi);
   end DD_Div;
   function DD_Artanh_Series (Z : DD) return DD is
      Z2    : constant DD := DD_Mul (Z, Z);
      Term  : DD := Z;
      Sum   : DD := Z;
      Odd   : Real := F.One;
      Stop  : constant Real := F.Epsilon * F.Epsilon;
      Piece : DD;
   begin
      for Unused in 1 .. 40 loop
         Term := DD_Mul (Term, Z2);
         Odd := Odd + F.Two;
         Piece := DD_Div (Term, (Odd, F.Zero));
         Sum := DD_Add (Sum, Piece);
         exit when abs Piece.Hi <= abs Sum.Hi * Stop;
      end loop;
      return DD_Add (Sum, Sum);
   end DD_Artanh_Series;
   function DD_Ln2 return DD
   is (DD_Artanh_Series
         (DD_Div ((F.One, F.Zero), (F.From_F64 (3.0), F.Zero))));
   function DD_Ln1p (X : DD) return DD is
      Arg   : DD := X;
      K     : Real := F.Zero;
      Steps : Natural := 0;
      Sum   : DD;
   begin
      while Arg.Hi > F.Half loop
         Arg := DD_Mul (DD_Sub (Arg, (F.One, F.Zero)), (F.Half, F.Zero));
         K := K + F.One;
         Steps := Steps + 1;
         exit when Steps > 4096;
      end loop;
      Sum := DD_Artanh_Series (DD_Div (Arg, DD_Add (Arg, (F.Two, F.Zero))));
      if K /= F.Zero then
         Sum := DD_Add (Sum, DD_Mul (DD_Ln2, (K, F.Zero)));
      end if;
      return Sum;
   end DD_Ln1p;
   function DD_Exp (X : DD) return DD is
      Term : DD := (F.One, F.Zero);
      Sum  : DD := Term;
      N    : Real := F.Zero;
      Stop : constant Real := F.Epsilon * F.Epsilon;
   begin
      for Unused in 1 .. 60 loop
         N := N + F.One;
         Term := DD_Div (DD_Mul (Term, X), (N, F.Zero));
         Sum := DD_Add (Sum, Term);
         exit when abs Term.Hi <= abs Sum.Hi * Stop;
      end loop;
      return Sum;
   end DD_Exp;
   function Ratio_Above_Mach0_Total_Pressure
     (Gamma, Ratio : Real) return Boolean
   is
      U  : constant DD :=
        DD_Mul (DD_Sub ((Gamma, F.Zero), (F.One, F.Zero)), (F.Half, F.Zero));
      Sl : constant DD := DD_Div (DD_Ln1p (U), DD_Add (U, U));
      P0 : constant DD := DD_Mul ((F.Two, F.Zero), DD_Exp ((-Sl.Hi, -Sl.Lo)));
   begin
      return Ratio > P0.Hi or else (Ratio = P0.Hi and then P0.Lo < F.Zero);
   end Ratio_Above_Mach0_Total_Pressure;
   --  Rust solve_monotone with a fixed bracket (Grow No or Up).
   generic
      with function Evaluate (X : Real) return Real;
   function Solve_Fixed (Target : Real; Up : Boolean) return F.Result;
   function Solve_Fixed (Target : Real; Up : Boolean) return F.Result is
      function Finish is new S.Refine (Evaluate);
      X      : S.Pair := (if Up then [1.0, 2.0] else [0.0, 1.0]);
      Y      : S.Pair := [Evaluate (X (False)), Evaluate (X (True))];
      Steps  : Natural := 0;
      Reason : constant String := "no value of the branch gives the target";
      function Inside return Boolean
      is ((Y (False) <= Target and then Target <= Y (True))
          or else (Y (True) <= Target and then Target <= Y (False)));
   begin
      if F.Is_NaN (Y (False)) or else F.Is_NaN (Y (True)) then
         return S.Value (F.NaN);
      end if;
      while not Inside loop
         Steps := Steps + 1;
         if not Up or else Steps > 2200 then
            return Failure (Reason);
         end if;
         X (False) := X (True);
         Y (False) := Y (True);
         X (True) := X (True) * F.Two;
         if not F.Is_Finite (X (True)) then
            return Failure (Reason);
         end if;
         Y (True) := Evaluate (X (True));
         if F.Is_NaN (Y (True)) then
            return S.Value (F.NaN);
         end if;
      end loop;
      return Finish (Target, X, Y);
   end Solve_Fixed;
   function Rayleigh_Mach_From_Total_Temperature_Ratio
     (Gamma, Ratio : Real; Branch : Regime) return F.Result
   is
      Checked : constant F.Result := Inputs (Gamma, Ratio);
      Limit   : Real;
      Scale   : Real;
      function Evaluate (Mach : Real) return Real;
      function Evaluate (Mach : Real) return Real is
         Y : constant F.Result :=
           R.Rayleigh_Total_Temperature_Ratio (Gamma, Mach);
      begin
         return (if Y.Ok then Y.Value else F.NaN);
      end Evaluate;
      function Find is new Solve_Fixed (Evaluate);
   begin
      if not Checked.Ok then
         return Checked;
      elsif Ratio = F.One then
         return S.Value (F.One);
      end if;
      Limit := ((Gamma - F.One) / Gamma) * ((Gamma + F.One) / Gamma);
      if Ratio > F.One or else (Branch = Supersonic and then Ratio <= Limit)
      then
         return
           Failure
             ("no Mach number of the branch gives the temperature ratio");
      elsif Branch = Subsonic and then Ratio = F.Zero then
         return S.Value (F.Zero);
      end if;
      --  Below epsilon^2 the leading term is the answer (finding F2).
      if Branch = Subsonic and then Ratio < F.Epsilon * F.Epsilon then
         Scale := F.Two * (Gamma + F.One);
         return S.Value (F.Sqrt (Ratio) / F.Sqrt (Scale));
      end if;
      return Find (Ratio, Branch = Supersonic);
   end Rayleigh_Mach_From_Total_Temperature_Ratio;
   function Rayleigh_Mach_From_Total_Pressure_Ratio
     (Gamma, Ratio : Real; Branch : Regime) return F.Result
   is
      Checked : constant F.Result := Inputs (Gamma, Ratio);
      --  A NoValue of the forward function becomes a ceiling, so the
      --  supersonic bracket stays monotone.
      function Evaluate (Mach : Real) return Real;
      function Evaluate (Mach : Real) return Real is
         Y : constant F.Result :=
           R.Rayleigh_Total_Pressure_Ratio (Gamma, Mach);
      begin
         return
           (if Y.Ok
            then Y.Value
            elsif Y.Kind = No_Value
            then F.Max
            else F.NaN);
      end Evaluate;
      function Find is new Solve_Fixed (Evaluate);
   begin
      if not Checked.Ok then
         return Checked;
      elsif Ratio = F.One then
         return S.Value (F.One);
      elsif Ratio < F.One then
         return Failure ("the total pressure ratio must be at least 1");
      elsif Branch = Subsonic
        and then Ratio_Above_Mach0_Total_Pressure (Gamma, Ratio)
      then
         return
           Failure
             ("no Mach number of the branch gives the total pressure ratio");
      end if;
      declare
         Root : constant F.Result := Find (Ratio, Branch = Supersonic);
      begin
         --  f(0) can sit one ulp under the true limit: Mach is zero.
         if not Root.Ok
           and then Root.Kind = No_Value
           and then Branch = Subsonic
         then
            return S.Value (F.Zero);
         end if;
         return Root;
      end;
   end Rayleigh_Mach_From_Total_Pressure_Ratio;
   function Rayleigh_Mach_From_Pressure_Ratio
     (Gamma, Ratio : Real) return F.Result
   is
      Checked : constant F.Result := Inputs (Gamma, Ratio);
      Limit   : DD;
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      Limit := Two_Sum (Gamma, F.One);
      if Ratio = F.Zero
        or else Ratio > Limit.Hi
        or else (Ratio = Limit.Hi and then Limit.Lo < F.Zero)
      then
         return Failure ("no finite Mach number gives the pressure ratio");
      end if;
      return S.Value (F.Sqrt (((Gamma + F.One) / Ratio - F.One) / Gamma));
   end Rayleigh_Mach_From_Pressure_Ratio;
   No_R : constant F.Correlation (1 .. 0, 1 .. 0) :=
     [others => [others => F.Zero]];

   function Rayleigh_Mach_From_Total_Temperature_Ratio
     (Gamma, Ratio : F.Measured; Branch : Regime; R : F.Correlation)
      return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Rayleigh_Mach_From_Total_Temperature_Ratio (V (1), V (2), Branch));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Ratio.Value],
           [Gamma.Std_Dev, Ratio.Std_Dev],
           [1.0, 0.0],
           "gamma,ratio",
           R);
   end Rayleigh_Mach_From_Total_Temperature_Ratio;

   function Rayleigh_Mach_From_Total_Temperature_Ratio
     (Gamma, Ratio : F.Measured; Branch : Regime) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Rayleigh_Mach_From_Total_Temperature_Ratio (V (1), V (2), Branch));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Ratio.Value],
           [Gamma.Std_Dev, Ratio.Std_Dev],
           [1.0, 0.0],
           "gamma,ratio",
           No_R);
   end Rayleigh_Mach_From_Total_Temperature_Ratio;

   function Rayleigh_Mach_From_Total_Pressure_Ratio
     (Gamma, Ratio : F.Measured; Branch : Regime; R : F.Correlation)
      return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Rayleigh_Mach_From_Total_Pressure_Ratio (V (1), V (2), Branch));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Ratio.Value],
           [Gamma.Std_Dev, Ratio.Std_Dev],
           [1.0, 0.0],
           "gamma,ratio",
           R);
   end Rayleigh_Mach_From_Total_Pressure_Ratio;

   function Rayleigh_Mach_From_Total_Pressure_Ratio
     (Gamma, Ratio : F.Measured; Branch : Regime) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Rayleigh_Mach_From_Total_Pressure_Ratio (V (1), V (2), Branch));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Ratio.Value],
           [Gamma.Std_Dev, Ratio.Std_Dev],
           [1.0, 0.0],
           "gamma,ratio",
           No_R);
   end Rayleigh_Mach_From_Total_Pressure_Ratio;

   function Rayleigh_Mach_From_Pressure_Ratio
     (Gamma, Ratio : F.Measured; R : F.Correlation) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Rayleigh_Mach_From_Pressure_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Ratio.Value],
           [Gamma.Std_Dev, Ratio.Std_Dev],
           [1.0, 0.0],
           "gamma,ratio",
           R);
   end Rayleigh_Mach_From_Pressure_Ratio;

   function Rayleigh_Mach_From_Pressure_Ratio
     (Gamma, Ratio : F.Measured) return F.Measured_Result
   is
      function Plain_Call (V : F.Gradient) return F.Result
      is (Rayleigh_Mach_From_Pressure_Ratio (V (1), V (2)));
      function Run is new U.Numeric (Plain_Call);
   begin
      return
        Run
          ([Gamma.Value, Ratio.Value],
           [Gamma.Std_Dev, Ratio.Std_Dev],
           [1.0, 0.0],
           "gamma,ratio",
           No_R);
   end Rayleigh_Mach_From_Pressure_Ratio;

end Ricemath_Rayleigh_Inverse;
