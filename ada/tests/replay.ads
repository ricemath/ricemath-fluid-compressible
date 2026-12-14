--  Test code: replays one function over its fixture rows.
--  The rules are those of replay in tests/common/mod.rs (routes O, X, P).
with Fixture_Reader;

package Replay is
   type Arg_Array is array (Positive range <>) of Long_Float;
   type Outcome (Ok : Boolean; Name_Length : Natural) is record
      case Ok is
         when True =>
            Value : Long_Float;

         when False =>
            --  Empty for NoValue, the argument name for InvalidInput.
            Name : String (1 .. Name_Length);
      end case;
   end record;
   type Report is record
      Rows, Error_Rows, X_Rows, Mono_Steps : Natural := 0;
      Worst                                : Long_Float := 0.0;
   end record;
   Replay_Failed : exception;
   --  err <= bound, false for NaN.
   function Within (Err, Bound : Long_Float) return Boolean;
   --  Args holds gamma, a1 and a2 in this order, each one only when the
   --  column is not "-".
   generic
      with
        function Call (Branch : String; Args : Arg_Array) return Outcome;
   function Run
     (Item          : Fixture_Reader.Table;
      Function_Name : String;
      Epsilon       : Long_Float) return Report;
end Replay;
