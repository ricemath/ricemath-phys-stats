with Ada.Characters.Latin_1;
with Ada.Command_Line;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with AUnit.Assertions;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Cases;
with AUnit.Test_Suites;
with Ricemath_Phys_Stats;
with Fixture;
with Replay;

procedure Run_Tests is
   use AUnit.Assertions;
   use Ricemath_Phys_Stats;
   use type AUnit.Status;

   type Basic_Case is new AUnit.Test_Cases.Test_Case with null record;

   overriding
   procedure Register_Tests (T : in out Basic_Case);

   overriding
   function Name (T : Basic_Case) return AUnit.Message_String;

   generic
      type Real is digits <>;
   procedure Check_Constants (Label : String);

   procedure Check_Constants (Label : String) is
   begin
      Assert (Real (Max_Count) = 1.0E6, "Max_Count " & Label);
      Assert (Real (Max_Mean) = 1.0E7, "Max_Mean " & Label);
   end Check_Constants;

   procedure Check_Float is new Check_Constants (Float);
   procedure Check_Long is new Check_Constants (Long_Float);

   procedure Test_Version (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Version = "0.1.1", "Version differs from Cargo.toml");
   end Test_Version;

   procedure Test_Texts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert
        (Display (Invalid ("mu", "must be at least 0"))
         = "invalid input mu: must be at least 0",
         "InvalidInput text");
      Assert
        (Display (No_Value_Error ("p-value underflows to 0"))
         = "no value: p-value underflows to 0",
         "NoValue text");
   end Test_Texts;

   procedure Test_Constants (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Check_Float ("Float");
      Check_Long ("Long_Float");
   end Test_Constants;

   function Row_Count (Path : String) return Integer is
      R : constant Fixture.Read_Result := Fixture.Read (Path);
   begin
      return (if R.Ok then Natural (R.Data.Rows.Length) else -1);
   end Row_Count;

   procedure Test_Fixture_Rows (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      --  Counts of the Go reader (go/internal/fixture): lines that are not
      --  comments, minus the column line.
      Assert (Row_Count ("tests/fixtures/cases.tsv") = 532, "cases.tsv rows");
      Assert
        (Row_Count ("tests/fixtures/cases_f32.tsv") = 517,
         "cases_f32.tsv rows");
   end Test_Fixture_Rows;

   procedure Test_Bad_Row (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      R       : constant Fixture.Read_Result :=
        Fixture.Read ("ada/tests/data/bad_row.tsv");
      Missing : constant Fixture.Read_Result :=
        Fixture.Read ("ada/tests/data/none.tsv");
   begin
      Assert (not Missing.Ok, "a missing file is an error");
      Assert (not R.Ok, "a bad row is an error");
      Assert
        (Ada.Strings.Fixed.Index (To_String (R.Message), "line 4") > 0,
         "the error names the line: " & To_String (R.Message));
   end Test_Bad_Row;

   procedure Test_Numbers (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);

      function Good (Text : String) return Boolean is
         Ok : Boolean;
         V  : constant Long_Float := Fixture.Number (Text, Ok);
      begin
         return Ok and then V = V;
      end Good;

      function Accepted (Text : String) return Boolean is
         Ok : Boolean;
         V  : constant Long_Float := Fixture.Number (Text, Ok);
         pragma Unreferenced (V);
      begin
         return Ok;
      end Accepted;

      function Value_Of (Text : String) return Long_Float is
         Ok : Boolean;
      begin
         return Fixture.Number (Text, Ok);
      end Value_Of;
   begin
      Assert (Good ("inf") and then Value_Of ("inf") > Long_Float'Last, "inf");
      Assert
        (Good ("-inf") and then Value_Of ("-inf") < -Long_Float'Last, "-inf");
      Assert (not (Value_Of ("NaN") = Value_Of ("NaN")), "nan");
      Assert
        (Fixture.Bits (Value_Of ("1e-09")) = 16#3E112E0BE826D695#, "1e-09");
      Assert (not Good (""), "empty field");
      Assert (not Good ("-"), "dash");
      Assert (not Good ("1x"), "bad text");
      Assert (not Good (ASCII.HT & "1"), "leading tab");
      Assert (not Good ("1" & ASCII.LF), "trailing newline");
      Assert (not Accepted ("nan(payload)"), "C NaN payload is not Rust text");
      Assert (not Good ("1" & ASCII.NUL & "2"), "embedded NUL");
      Assert (Good ("+.5e-2"), "signed decimal");
      Assert (Good ("INFINITY"), "case insensitive infinity");
      Assert (Accepted ("NaN"), "NaN is a number");
      Assert (not Accepted ("."), "a decimal point needs digits");
      Assert (not Accepted ("1e+"), "an exponent needs digits");
   end Test_Numbers;

   procedure Test_Fields (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Tab  : constant Character := Ada.Characters.Latin_1.HT;
      Line : constant String := Tab & "value" & Tab & Tab;
   begin
      Assert (Fixture.Field (Line, 1) = "", "leading empty field");
      Assert (Fixture.Field (Line, 2) = "value", "named field");
      Assert (Fixture.Field (Line, 3) = "", "middle empty field");
      Assert (Fixture.Field (Line, 4) = "", "trailing empty field");
      Assert (Fixture.Field (Line, 5) = "", "missing field");
      Assert (Fixture.Field ("", 1) = "", "empty line");
      Assert (Fixture.Field ("abc", 1) = "abc", "one column");
   end Test_Fields;

   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Eps : constant Long_Float := Long_Float'Epsilon;
   begin
      Assert (Replay.Route_O (1.0, 1.0, Eps, 0.0, 16.0), "exact, scale 0");
      Assert
        (not Replay.Route_O (1.0 + Eps, 1.0, Eps, 0.0, 16.0),
         "scale 0 needs equal");
      Assert (Replay.Route_O (1.0 + Eps, 1.0, Eps, 1.0, 16.0), "inside");
      Assert
        (not Replay.Route_O (1.0 + 32.0 * Eps, 1.0, Eps, 1.0, 16.0),
         "outside");
      Assert (Replay.Route_X (1.0 + Eps, 1.0, Eps, 1.0, 16.0, 1.0), "X");
      Assert
        (Replay.Route_O (1.0 + 16.0 * Eps, 1.0, Eps, 1.0, 16.0),
         "inclusive O bound");
      Assert
        (Replay.Route_X (2.0, 1.0, Eps, 0.0, 16.0, 1.5),
         "X includes independent reference distance");
      Assert
        (not Replay.Route_X (2.0 + Eps * 2.0, 1.0, Eps, 0.0, 16.0, 1.5),
         "outside X bound");
      Assert (Replay.Same_Bits (0.5, 0.5), "same bits");
      Assert (not Replay.Same_Bits (0.0, -0.0), "zero signs differ");
   end Test_Replay;

   procedure Register_Tests (T : in out Basic_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine
        (T, Test_Version'Unrestricted_Access, "Version equals Cargo.toml");
      Register_Routine
        (T, Test_Texts'Unrestricted_Access, "Error texts equal Rust");
      Register_Routine
        (T, Test_Constants'Unrestricted_Access, "Constants equal Rust");
      Register_Routine
        (T, Test_Fixture_Rows'Unrestricted_Access, "Fixture rows equal Go");
      Register_Routine
        (T, Test_Bad_Row'Unrestricted_Access, "A bad row names the line");
      Register_Routine
        (T, Test_Numbers'Unrestricted_Access, "Numbers parse like Rust");
      Register_Routine
        (T,
         Test_Fields'Unrestricted_Access,
         "Empty fields keep their positions");
      Register_Routine
        (T, Test_Replay'Unrestricted_Access, "Replay rules equal Rust");
   end Register_Tests;

   function Name (T : Basic_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Basic");
   end Name;

   Test : aliased Basic_Case;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      S : constant AUnit.Test_Suites.Access_Test_Suite :=
        AUnit.Test_Suites.New_Suite;
   begin
      S.Add_Test (Test'Unchecked_Access);
      return S;
   end Suite;

   function Runner is new AUnit.Run.Test_Runner_With_Status (Suite);

   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   if Runner (Reporter) /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Run_Tests;
