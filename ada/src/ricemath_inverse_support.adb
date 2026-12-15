--  Copyright (c) 2026 Kevin J. Rice

package body Ricemath_Inverse_Support is
   use Ricemath_Fluid_Compressible;
   function Failure (Kind : Solve_Error; Reason : String) return F.Result
   is (False, Kind, 0, Reason'Length, (Kind, 0, Reason'Length, Reason));
   function Value (X : Real) return F.Result
   is (if F.Is_Finite (X)
       then (True, No_Value, 0, 0, X)
       else
         Failure (No_Value, "the result is not a finite value of the type"));
   function Invalid (Name, Reason : String) return F.Result
   is (False,
       Invalid_Input,
       Name'Length,
       Reason'Length,
       (Invalid_Input, Name'Length, Reason'Length, Reason, Name));
   function Inputs (Gamma, X : Real; Name : String := "ratio") return F.Result
   is (if not F.Is_Finite (Gamma) or else Gamma <= 1.0
       then Invalid ("gamma", "must be finite and greater than 1")
       elsif not F.Is_Finite (X) or else X < 0.0
       then Invalid (Name, "must be finite and at least 0")
       else Value (0.0));
   type Bracket is record
      Lo, Hi, F_Lo, F_Hi : Real;
   end record;
   function Inside (A, B, Target : Real) return Boolean
   is ((A <= Target and then Target <= B)
       or else (B <= Target and then Target <= A));
   function Grow
     (Evaluate : not null access function (X : Real) return F.Result;
      Target   : Real;
      Branch   : Regime;
      B        : in out Bracket) return F.Result;
   function Grow
     (Evaluate : not null access function (X : Real) return F.Result;
      Target   : Real;
      Branch   : Regime;
      B        : in out Bracket) return F.Result
   is
      Steps   : Natural := 0;
      function At_End (Low : Boolean) return F.Result;
      function At_End (Low : Boolean) return F.Result is
         R : constant F.Result := Evaluate ((if Low then B.Lo else B.Hi));
      begin
         if R.Ok then
            if Low then
               B.F_Lo := R.Value;
            else
               B.F_Hi := R.Value;
            end if;
         end if;
         return R;
      end At_End;
      Missing : constant String := "no value of the branch gives the target";
   begin
      declare
         L : constant F.Result := At_End (True);
      begin
         if not L.Ok then
            return L;
         end if;
      end;
      declare
         H : constant F.Result := At_End (False);
      begin
         if not H.Ok then
            return H;
         end if;
      end;
      while not Inside (B.F_Lo, B.F_Hi, Target) loop
         Steps := Steps + 1;
         if Steps > 2200 then
            return Failure (No_Value, Missing);
         end if;
         if Branch = Supersonic then
            B.Lo := B.Hi;
            B.F_Lo := B.F_Hi;
            B.Hi := B.Hi * 2.0;
            if not F.Is_Finite (B.Hi) then
               return Failure (No_Value, Missing);
            end if;
         else
            B.Hi := B.Lo;
            B.F_Hi := B.F_Lo;
            B.Lo := B.Lo * 0.5;
            if B.Lo = 0.0 then
               return Failure (No_Value, Missing);
            end if;
         end if;
         declare
            R : constant F.Result := At_End (Branch = Subsonic);
         begin
            if not R.Ok then
               return R;
            end if;
         end;
      end loop;
      return Value (0.0);
   end Grow;
   function Refine
     (Evaluate : not null access function (X : Real) return F.Result;
      Target   : Real;
      B        : in out Bracket) return F.Result;
   function Refine
     (Evaluate : not null access function (X : Real) return F.Result;
      Target   : Real;
      B        : in out Bracket) return F.Result
   is
      G_Lo             : Real := B.F_Lo - Target;
      G_Hi             : Real := B.F_Hi - Target;
      W_Lo             : Real := G_Lo;
      W_Hi             : Real := G_Hi;
      Negative         : constant Boolean := G_Lo < 0.0;
      Last_End         : Integer := 0;
      Width_0, Width_1 : Real := B.Hi - B.Lo;
      Width, X, Gx     : Real;
      function Narrow return Boolean
      is (B.Hi - B.Lo <= 2.0 * F.Epsilon * F.Maximum (abs B.Lo, abs B.Hi));
      function Best return F.Result
      is (Value ((if abs G_Lo <= abs G_Hi then B.Lo else B.Hi)));
   begin
      for Step in 1 .. 200 loop
         Width := B.Hi - B.Lo;
         exit when Narrow;
         X := B.Hi - W_Hi * (Width / (W_Hi - W_Lo));
         if not (X > B.Lo and then X < B.Hi) or else Width > 0.5 * Width_0 then
            X := B.Lo + Width * 0.5;
         end if;
         Width_0 := Width_1;
         Width_1 := Width;
         exit when X <= B.Lo or else X >= B.Hi;
         declare
            R : constant F.Result := Evaluate (X);
         begin
            if not R.Ok then
               return R;
            end if;
            if R.Value = Target then
               return Value (X);
            end if;
            Gx := R.Value - Target;
         end;
         if (Gx < 0.0) = Negative then
            B.Lo := X;
            G_Lo := Gx;
            W_Lo := Gx;
            if Last_End = -1 then
               W_Hi := W_Hi * 0.5;
            end if;
            Last_End := -1;
         else
            B.Hi := X;
            G_Hi := Gx;
            W_Hi := Gx;
            if Last_End = 1 then
               W_Lo := W_Lo * 0.5;
            end if;
            Last_End := 1;
         end if;
         if Narrow then
            return Best;
         end if;
      end loop;
      if Narrow or else B.Lo + (B.Hi - B.Lo) * 0.5 <= B.Lo then
         return Best;
      end if;
      return
        Failure
          (No_Convergence, "the bracketing solver reached its step limit");
   end Refine;
   function Solve
     (Evaluate : not null access function (X : Real) return F.Result;
      Target   : Real;
      Branch   : Regime) return F.Result
   is
      B : Bracket :=
        (if Branch = Subsonic
         then (0.5, 1.0, 0.0, 0.0)
         else (1.0, 2.0, 0.0, 0.0));
      R : constant F.Result := Grow (Evaluate, Target, Branch, B);
   begin
      if not R.Ok then
         return R;
      end if;
      if B.F_Lo = Target then
         return Value (B.Lo);
      end if;
      if B.F_Hi = Target then
         return Value (B.Hi);
      end if;
      return Refine (Evaluate, Target, B);
   end Solve;
end Ricemath_Inverse_Support;
