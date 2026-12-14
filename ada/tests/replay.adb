with Ada.Containers.Indefinite_Hashed_Maps;
with Ada.Strings.Hash;
with Ada.Strings.Unbounded;

package body Replay is
   use Ada.Strings.Unbounded;
   use Fixture_Reader;

   function Within (Err, Bound : Long_Float) return Boolean is
   begin
      return Err <= Bound;
   end Within;

   type Step is record
      Y, Bound : Long_Float;
   end record;
   package Step_Maps is new
     Ada.Containers.Indefinite_Hashed_Maps
       (String, Step, Ada.Strings.Hash, "=");

   function Run
     (Item          : Fixture_Reader.Table;
      Function_Name : String;
      Epsilon       : Long_Float) return Report
   is
      Result   : Report;
      Failures : Unbounded_String;
      Count    : Natural := 0;
      Last     : Step_Maps.Map;

      procedure Fail (Row : Positive; Text : String);
      function Args_Of (Row : Positive) return Arg_Array;
      procedure Check_Error (Row : Positive; Want : String; Got : Outcome);
      procedure Check_Value (Row : Positive; Y : Long_Float);

      procedure Fail (Row : Positive; Text : String) is
      begin
         Count := Count + 1;
         Append
           (Failures,
            To_String (Item.Name) & " " & Function_Name & " row"
            & Positive'Image (Row) & ": " & Text & ASCII.LF);
      end Fail;

      function Args_Of (Row : Positive) return Arg_Array is
         Values : Arg_Array (1 .. 3);
         Used   : Natural := 0;
      begin
         for Index in 1 .. 3 loop
            declare
               Name : constant String :=
                 (case Index is
                    when 1 => "gamma",
                    when 2 => "a1",
                    when others => "a2");
               Text : constant String := Field (Item, Row, Name);
            begin
               if not Is_Absent (Text) then
                  Used := Used + 1;
                  Values (Used) := Number (Text);
               end if;
            end;
         end loop;
         return Values (1 .. Used);
      end Args_Of;

      procedure Check_Error
        (Row : Positive; Want : String; Got : Outcome) is
         Prefix : constant String := "InvalidInput:";
         Valid  : Boolean;
      begin
         if Want'Length > Prefix'Length
           and then Want (Want'First .. Want'First + Prefix'Length - 1)
                    = Prefix
         then
            Valid :=
              not Got.Ok
              and then Got.Name
                       = Want (Want'First + Prefix'Length .. Want'Last);
         else
            Valid := not Got.Ok and then Got.Name_Length = 0;
         end if;
         if not Valid then
            Fail (Row, "expected " & Want);
         end if;
      end Check_Error;

      procedure Check_Value (Row : Positive; Y : Long_Float) is
         O      : constant Long_Float := Number (Field (Item, Row, "o"));
         Unit   : constant Long_Float :=
           Epsilon * Number (Field (Item, Row, "scale"));
         Bound  : constant Long_Float :=
           Number (Field (Item, Row, "k")) * Unit;
         Gamma  : constant String := Field (Item, Row, "gamma");
         Way    : constant String := Field (Item, Row, "mono");
         X_Text : constant String := Field (Item, Row, "x");
      begin
         if Unit > 0.0 then
            Result.Worst := Long_Float'Max (Result.Worst, abs (Y - O) / Unit);
         end if;
         if not Within (abs (Y - O), Bound) then
            Fail (Row, "route O: got" & Long_Float'Image (Y)
                  & ", oracle" & Long_Float'Image (O));
         end if;
         if not Is_Absent (X_Text) then
            Result.X_Rows := Result.X_Rows + 1;
            if not Within
                (abs (Y - Number (X_Text)),
                 Bound + abs (Number (X_Text) - O))
            then
               Fail (Row, "route X: got" & Long_Float'Image (Y));
            end if;
         end if;
         if not Is_Absent (Way) then
            if Last.Contains (Gamma) then
               declare
                  Before : constant Step := Last (Gamma);
                  Move   : constant Long_Float :=
                    (if Way = "up" then Y - Before.Y else Before.Y - Y);
               begin
                  Result.Mono_Steps := Result.Mono_Steps + 1;
                  if not Within
                           (-Move,
                            2.0 * Long_Float'Max (Bound, Before.Bound))
                  then
                     Fail (Row, "route P: not " & Way);
                  end if;
               end;
            end if;
            Last.Include (Gamma, (Y, Bound));
         end if;
      end Check_Value;
   begin
      for Row in 1 .. Positive (Item.Rows.Length) loop
         if Field (Item, Row, "function") = Function_Name then
            Result.Rows := Result.Rows + 1;
            declare
               Got   : constant Outcome :=
                 Call (Field (Item, Row, "branch"), Args_Of (Row));
               Error : constant String := Field (Item, Row, "error");
            begin
               if Error /= "-" then
                  Result.Error_Rows := Result.Error_Rows + 1;
                  Check_Error (Row, Error, Got);
               elsif Got.Ok then
                  Check_Value (Row, Got.Value);
               else
                  Fail (Row, "unexpected error");
               end if;
            end;
         end if;
      end loop;
      if Result.Rows = 0 then
         raise Replay_Failed
           with To_String (Item.Name) & ": no rows of " & Function_Name;
      end if;
      if Count > 0 then
         raise Replay_Failed
           with Natural'Image (Count) & " failed rows:" & ASCII.LF
                & To_String (Failures);
      end if;
      return Result;
   end Run;
end Replay;
