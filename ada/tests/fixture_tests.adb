with Ada.Exceptions;
with Ada.IO_Exceptions;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with AUnit.Test_Caller;

with Fixture_Reader;
with Replay;

package body Fixture_Tests is
   use AUnit.Assertions;
   use Fixture_Reader;


   function Data_Lines (Path : String) return Natural;
   function Header_Rows (Path : String) return Natural;
   function Zero_Call
     (Branch : String; Args : Replay.Arg_Array) return Replay.Outcome;

   --  The count is the number of lines that are not comments, less the header.
   function Data_Lines (Path : String) return Natural is
      File  : Ada.Text_IO.File_Type;
      Count : Integer := -1;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length = 0 or else Line (Line'First) /= '#' then
               Count := Count + 1;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      return Count;
   end Data_Lines;

   --  The header of each file states its row count as "; N rows".
   function Header_Rows (Path : String) return Natural is
      File : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            Stop : constant Natural := Ada.Strings.Fixed.Index (Line, " rows");
            Pos  : Natural;
         begin
            if Line (Line'First) = '#' and then Stop > 0
              and then Ada.Strings.Fixed.Index (Line, "file:") /= 0
            then
               Ada.Text_IO.Close (File);
               Pos := Ada.Strings.Fixed.Index (Line (1 .. Stop - 1), " ",
                                               Ada.Strings.Backward);
               return Natural'Value (Line (Pos + 1 .. Stop - 1));
            end if;
         end;
      end loop;
   end Header_Rows;

   procedure Row_Counts (Object : in out Test) is
      pragma Unreferenced (Object);
   begin
      for Which in 1 .. 2 loop
         declare
            Path : constant String :=
              (if Which = 1 then "tests/fixtures/values.tsv"
               else "tests/fixtures/values_f32.tsv");
            Item : constant Table := Read (Path);
         begin
            Assert (Natural (Item.Rows.Length) = Data_Lines (Path),
                    Path & ": row count");
            Assert (Natural (Item.Rows.Length) = Header_Rows (Path),
                    Path & ": header row count");
            Assert (Col (Item, "function") = 1, "column function");
            Assert (Col (Item, "missing") = 0, "absent column");
         end;
      end loop;
   end Row_Counts;

   procedure Bad_Row (Object : in out Test) is
      pragma Unreferenced (Object);
      Lines  : Field_Vectors.Vector;
      Raised : Boolean := False;
   begin
      Lines.Append ("# comment");
      Lines.Append ("a" & ASCII.HT & "b");
      Lines.Append ("1" & ASCII.HT & "2");
      Lines.Append ("1");
      begin
         declare
            Item : constant Table := Parse ("t.tsv", Lines);
            pragma Unreferenced (Item);
         begin
            null;
         end;
      exception
         when Error : Ada.IO_Exceptions.Data_Error =>
            Raised := True;
            Assert
              (Ada.Strings.Fixed.Index
                 (Ada.Exceptions.Exception_Message (Error), "line 4") /= 0,
               "the error names the line");
      end;
      Assert (Raised, "a bad row raises an error");
   end Bad_Row;

   procedure Numbers (Object : in out Test) is
      pragma Unreferenced (Object);
      Raised : Boolean := False;
   begin
      Assert (Number ("nan") /= Number ("nan"), "nan");
      Assert (Number ("inf") > Long_Float'Last, "inf");
      Assert (Number ("-inf") < -Long_Float'Last, "-inf");
      Assert (Number ("1.5") = 1.5, "decimal");
      Assert (Is_Absent ("-") and not Is_Absent ("0"), "absent field");
      begin
         Assert (Number ("x") = 0.0, "never");
      exception
         when Ada.IO_Exceptions.Data_Error =>
            Raised := True;
      end;
      Assert (Raised, "bad number");
   end Numbers;

   function Zero_Call
     (Branch : String; Args : Replay.Arg_Array) return Replay.Outcome is
      pragma Unreferenced (Branch, Args);
   begin
      return (Ok => True, Name_Length => 0, Value => 0.0);
   end Zero_Call;
   function Zero_Run is new Replay.Run (Zero_Call);

   procedure Replay_Rejects (Object : in out Test) is
      pragma Unreferenced (Object);
      Item   : constant Table := Read ("tests/fixtures/values.tsv");
      Report : Replay.Report;
      pragma Unreferenced (Report);
      Failed : Boolean := False;
   begin
      Assert
        (Replay.Within (1.0, 1.0) and not Replay.Within (Number ("nan"), 1.0),
         "within");
      begin
         Report := Zero_Run (Item, "no_such_function", 2.0**(-52));
      exception
         when Error : Replay.Replay_Failed =>
            Failed := Ada.Strings.Fixed.Index
              (Ada.Exceptions.Exception_Message (Error), "no rows of") /= 0;
      end;
      Assert (Failed, "unknown function");
      Failed := False;
      begin
         Report :=
           Zero_Run (Item, "isentropic_temperature_ratio", 2.0**(-52));
      exception
         when Replay.Replay_Failed =>
            Failed := True;
      end;
      Assert (Failed, "a wrong result is rejected");
   end Replay_Rejects;

   package Caller is new AUnit.Test_Caller (Test);

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Tests : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Tests.Add_Test (Caller.Create ("Fixture row counts", Row_Counts'Access));
      Tests.Add_Test (Caller.Create ("Bad row names line", Bad_Row'Access));
      Tests.Add_Test (Caller.Create ("Number fields", Numbers'Access));
      Tests.Add_Test
        (Caller.Create
           ("Replay rejects wrong results", Replay_Rejects'Access));
      return Tests;
   end Suite;
end Fixture_Tests;
