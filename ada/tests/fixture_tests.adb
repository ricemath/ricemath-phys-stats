with Ada.Directories;
with Ada.Exceptions;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions;

with Fixture_Reader;
with Fixture_Replay;
with Ricemath_Phys_Stats;
with Ricemath_Phys_Stats.Float_Ops;

package body Fixture_Tests is

   use AUnit.Assertions;
   use Ada.Strings.Unbounded;

   --  Row counts of the Go reader: lines that are not comments, less the
   --  column line.
   Go_Rows_F64 : constant := 532;
   Go_Rows_F32 : constant := 517;

   package Ops is new Ricemath_Phys_Stats.Float_Ops (Long_Float);
   package Ops32 is new Ricemath_Phys_Stats.Float_Ops (Float);

   function Path (Is_Float : Boolean) return String
   is (Fixture_Reader.Fixture_Dir & "/"
       & Fixture_Replay.Fixture_Name (Is_Float));

   procedure Test_Row_Counts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert
        (Natural (Fixture_Reader.Read (Path (False)).Rows.Length)
         = Go_Rows_F64, "cases.tsv rows");
      Assert
        (Natural (Fixture_Reader.Read (Path (True)).Rows.Length)
         = Go_Rows_F32, "cases_f32.tsv rows");
      Assert
        (Natural (Fixture_Replay.Cases (Path (False)).Length) = Go_Rows_F64,
         "cases.tsv cases");
      Assert
        (Natural (Fixture_Replay.Cases (Path (True)).Length) = Go_Rows_F32,
         "cases_f32.tsv cases");
   end Test_Row_Counts;

   procedure Test_Bad_Row (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Name   : constant String := "/tmp/ricemath_bad_fixture.tsv";
      File   : Ada.Text_IO.File_Type;
      Caught : Boolean := False;
   begin
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, Name);
      Ada.Text_IO.Put_Line (File, "# comment");
      Ada.Text_IO.Put_Line (File, "a" & ASCII.HT & "b");
      Ada.Text_IO.Put_Line (File, "1" & ASCII.HT & "2");
      Ada.Text_IO.Put_Line (File, "3");
      Ada.Text_IO.Close (File);
      begin
         declare
            Unused : constant Fixture_Reader.Table :=
              Fixture_Reader.Read (Name);
         begin
            null;
         end;
      exception
         when E : Fixture_Reader.Fixture_Error =>
            Caught := True;
            declare
               Text : constant String := Ada.Exceptions.Exception_Message (E);
            begin
               Assert
                 (Ada.Strings.Fixed.Index (Text, "line 4") > 0,
                  "message names the line: " & Text);
            end;
      end;
      Ada.Directories.Delete_File (Name);
      Assert (Caught, "bad row raises Fixture_Error");
   end Test_Bad_Row;

   procedure Test_Numbers (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Ops.Is_NaN (Fixture_Reader.Parse_Float ("nan")), "nan");
      Assert (Ops.Is_NaN (Fixture_Reader.Parse_Float ("-")), "dash");
      Assert (not Ops.Is_Finite (Fixture_Reader.Parse_Float ("inf")), "inf");
      Assert (Fixture_Reader.Parse_Float ("-inf") < 0.0, "-inf");
      Assert (Fixture_Reader.Parse_Float ("1e-05") = 1.0E-5, "1e-05");
   end Test_Numbers;

   function Echo
     (C : Fixture_Replay.Fixture_Case) return Fixture_Replay.Outcome
   is
      Result : Fixture_Replay.Outcome;
      Code   : constant String := To_String (C.Error);
   begin
      if Code = "NoValue" then
         Result.Failed := True;
         Result.Error := Ricemath_Phys_Stats.No_Value_Error ("x");
      elsif Code /= "-" then
         Result.Failed := True;
         Result.Error :=
           Ricemath_Phys_Stats.Invalid
             (Code (Code'First + 13 .. Code'Last), "x");
      else
         Result.Count := C.Index + 1;
         Result.Values (C.Index + 1) := C.O;
      end if;
      return Result;
   end Echo;

   function Off (C : Fixture_Replay.Fixture_Case) return Fixture_Replay.Outcome
   is
      Result : Fixture_Replay.Outcome := Echo (C);
   begin
      if Result.Count > 0 then
         Result.Values (Result.Count) := Result.Values (Result.Count) + 1.0;
      end if;
      return Result;
   end Off;

   function Replay_Echo is new
     Fixture_Replay.Replay (Long_Float'Epsilon, Echo);
   function Replay_Off is new Fixture_Replay.Replay (Long_Float'Epsilon, Off);

   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      All_Cases : constant Fixture_Replay.Case_Vectors.Vector :=
        Fixture_Replay.Cases (Path (False));
      Good      : constant Fixture_Replay.Report :=
        Replay_Echo (All_Cases, "normal_sf");
      Bad       : constant Fixture_Replay.Report :=
        Replay_Off (All_Cases, "normal_sf");
      Missing   : constant Fixture_Replay.Report :=
        Replay_Echo (All_Cases, "no_such_function");
   begin
      Assert (Good.Rows > 0, "normal_sf has rows");
      Assert (Good.Failures = 0, "echo passes: " & To_String (Good.Message));
      Assert (Bad.Failures > 0, "a wrong value fails");
      Assert (Missing.Failures = 1, "a missing function fails");
   end Test_Replay;

   procedure Test_Replay_Errors (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      All_Cases : constant Fixture_Replay.Case_Vectors.Vector :=
        Fixture_Replay.Cases (Path (False));
      Found     : Boolean := False;
   begin
      for C of All_Cases loop
         if To_String (C.Error) /= "-" and then C.Index = 0 then
            declare
               R : constant Fixture_Replay.Report :=
                 Replay_Echo (All_Cases, To_String (C.Function_Name));
            begin
               Assert (R.Error_Rows > 0, "error rows are counted");
               Found := True;
            end;
            exit;
         end if;
      end loop;
      Assert (Found, "the fixture has an error row");
   end Test_Replay_Errors;

   procedure Test_Float_Ops (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Tol : constant Long_Float := 4.0 * Long_Float'Epsilon;

      function Near (A, B : Long_Float) return Boolean
      is (abs (A - B) <= Tol * abs B);
   begin
      Assert (Near (Ops.Exp (1.0), 2.718281828459045), "exp 1");
      Assert (Near (Ops.Ln (2.0), 0.6931471805599453), "ln 2");
      Assert (Near (Ops.Expm1 (1.0E-10), 1.00000000005E-10), "expm1 small");
      Assert (Near (Ops.Ln1p (1.0E-10), 9.9999999995E-11), "ln1p small");
      Assert (Near (Ops.Sqrt (2.0), 1.4142135623730951), "sqrt 2");
      Assert (Ops.Floor (-1.5) = -2.0, "floor");
      Assert (Ops.Is_NaN (Ops.Ln (-1.0)), "ln of a negative is NaN");
      Assert (Ops.Ln (0.0) < -Long_Float'Last, "ln 0 is -inf");
      Assert (Ops.Exp (1000.0) > Long_Float'Last, "exp overflow is inf");
      Assert (Ops.Exp (-1000.0) = 0.0, "exp underflow is 0");
      Assert (Ops.Fmin (Ops.Not_A_Number, 1.0) = 1.0, "fmin unordered");
      Assert (Ops.Is_NaN (Ops.Fmax (1.0, Ops.Not_A_Number)), "fmax second");
      Assert (Ops.Epsilon = 2.0 ** (-52), "epsilon f64");
      Assert (Ops32.Epsilon = 2.0 ** (-23), "epsilon f32");
      Assert (Ops32.From_F64 (0.1) = Float (0.1), "from f64");
      Assert (abs (Ops32.Exp (1.0) - 2.7182817) < 1.0E-6, "exp 1 f32");
   end Test_Float_Ops;

   procedure Register_Tests (T : in out Fixture_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine
        (T, Test_Row_Counts'Access, "Row counts equal the Go reader");
      Register_Routine (T, Test_Bad_Row'Access, "A bad row names its line");
      Register_Routine (T, Test_Numbers'Access, "Numbers parse like Rust");
      Register_Routine (T, Test_Replay'Access, "Replay rules");
      Register_Routine (T, Test_Replay_Errors'Access, "Replay error rows");
      Register_Routine (T, Test_Float_Ops'Access, "Float helpers");
   end Register_Tests;

   function Name (T : Fixture_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Fixtures");
   end Name;

end Fixture_Tests;
