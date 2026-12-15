with Ada.Directories;
with Ada.Exceptions;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions;
with Fixture_Reader;
with Fixture_Replay;
with Ricemath_Phys_Stats.Float_Ops;

package body Fixture_Tests is
   use AUnit.Assertions;
   use Fixture_Replay;
   use type Ada.Strings.Unbounded.Unbounded_String;
   package Ops is new Ricemath_Phys_Stats.Float_Ops (Long_Float);

   --  Row counts of the Go reader: lines that are not comments, less the
   --  column line.
   function Path (Name : String) return String
   is (Fixture_Reader.Fixture_Dir & "/" & Name);

   procedure Test_Row_Counts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Natural (Cases (Path ("cases.tsv")).Length) = 532, "f64 rows");
      Assert (Natural (Cases (Path ("cases_f32.tsv")).Length) = 517,
              "f32 rows");
   end Test_Row_Counts;

   procedure Test_Bad_Row (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Name : constant String := "/tmp/ricemath_bad_fixture.tsv";
      File : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, Name);
      Ada.Text_IO.Put_Line (File, "# comment");
      Ada.Text_IO.Put_Line (File, "a" & ASCII.HT & "b");
      Ada.Text_IO.Put_Line (File, "1" & ASCII.HT & "2");
      Ada.Text_IO.Put_Line (File, "3");
      Ada.Text_IO.Close (File);
      begin
         Assert (Fixture_Reader.Read (Name).Rows.Is_Empty, "must raise");
      exception
         when E : Fixture_Reader.Fixture_Error =>
            Assert (Ada.Strings.Fixed.Index
                      (Ada.Exceptions.Exception_Message (E), "line 4") > 0,
                    "message names the line");
      end;
      Ada.Directories.Delete_File (Name);
      Assert (Ops.Is_NaN (Fixture_Reader.Parse_Float ("nan")), "nan");
      Assert (not Ops.Is_Finite (Fixture_Reader.Parse_Float ("inf")), "inf");
      Assert (Fixture_Reader.Parse_Float ("1e-05") = 1.0E-5, "1e-05");
   end Test_Bad_Row;

   function Echo (C : Fixture_Replay.Fixture_Case) return Outcome is
      Result : Outcome;
   begin
      if C.Error /= "-" then
         Result.Failed := True;
         Result.Error := Ricemath_Phys_Stats.No_Value_Error ("x");
      else
         Result.Count := C.Index + 1;
         Result.Values (C.Index + 1) := C.O;
      end if;
      return Result;
   end Echo;

   function Off (C : Fixture_Replay.Fixture_Case) return Outcome is
      Result : Outcome := Echo (C);
   begin
      if Result.Count > 0 then
         Result.Values (Result.Count) := Result.Values (Result.Count) + 1.0;
      end if;
      return Result;
   end Off;

   function Replay_Echo is new Replay (Long_Float'Epsilon, Echo);
   function Replay_Off is new Replay (Long_Float'Epsilon, Off);

   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      All_Cases : constant Case_Vectors.Vector := Cases (Path ("cases.tsv"));
   begin
      Assert (Replay_Echo (All_Cases, "normal_sf").Rows > 0, "has rows");
      Assert (Replay_Echo (All_Cases, "normal_sf").Failures = 0, "echo passes");
      Assert (Replay_Off (All_Cases, "normal_sf").Failures > 0, "wrong fails");
      Assert (Replay_Echo (All_Cases, "none").Failures = 1, "missing fails");
   end Test_Replay;

   procedure Test_Float_Ops (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      function Near (A, B : Long_Float) return Boolean
      is (abs (A - B) <= 4.0 * Long_Float'Epsilon * abs B);
   begin
      Assert (Near (Ops.Exp (1.0), 2.718281828459045), "exp 1");
      Assert (Near (Ops.Ln (2.0), 0.6931471805599453), "ln 2");
      Assert (Near (Ops.Expm1 (1.0E-10), 1.00000000005E-10), "expm1 small");
      Assert (Near (Ops.Ln1p (1.0E-10), 9.9999999995E-11), "ln1p small");
      Assert (Near (Ops.Sqrt (2.0), 1.4142135623730951), "sqrt 2");
      Assert (Ops.Floor (-1.5) = -2.0, "floor");
      Assert (Ops.Is_NaN (Ops.Ln (-1.0)), "ln of a negative is NaN");
      Assert (not Ops.Is_Finite (Ops.Ln (0.0)), "ln 0 is -inf");
      Assert (Ops.Exp (1000.0) > Long_Float'Last, "exp overflow is inf");
      Assert (Ops.Exp (-1000.0) = 0.0, "exp underflow is 0");
      Assert (Ops.Fmin (Ops.Not_A_Number, 1.0) = 1.0, "fmin unordered");
   end Test_Float_Ops;

   procedure Register_Tests (T : in out Fixture_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Row_Counts'Access, "Row counts equal Go");
      Register_Routine (T, Test_Bad_Row'Access, "Bad row names its line");
      Register_Routine (T, Test_Replay'Access, "Replay rules");
      Register_Routine (T, Test_Float_Ops'Access, "Float helpers");
   end Register_Tests;

   function Name (T : Fixture_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Fixtures");
   end Name;
end Fixture_Tests;
