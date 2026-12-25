with Ada.Text_IO;
with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Phys_Stats;
with Ricemath_Phys_Stats.Count_Ratio;
--  SPARK_Mode is Off: tests compare IEEE float values.

package body Count_Ratio_Tests
  with SPARK_Mode => Off
is
   use AUnit.Assertions;
   use Ricemath_Phys_Stats;

   subtype Real is Long_Float;
   package Cr is new Ricemath_Phys_Stats.Count_Ratio (Real);

   function Close (Got, Want : Real) return Boolean
   is (abs (Got - Want) <= 1.0E-9 + 1.0E-9 * abs Want);

   function Num (S : String) return Real
   is (Fixture_Reader.Parse_Float (S));

   --  Splits S at Sep; the Index-th piece (1-based), or "" when absent.
   function Piece (S : String; Sep : Character; Index : Positive) return String
   is
      First : Positive := S'First;
      Count : Positive := 1;
   begin
      for I in S'Range loop
         if S (I) = Sep then
            if Count = Index then
               return S (First .. I - 1);
            end if;
            Count := Count + 1;
            First := I + 1;
         end if;
      end loop;
      return (if Count = Index then S (First .. S'Last) else "");
   end Piece;

   function Method_Of (Args : String) return Cr.Ratio_Method is
      Name : constant String := Piece (Args, '|', 6);
   begin
      if Name = "exact" then
         return (Kind => Cr.Exact, others => <>);
      elsif Name = "wilson" then
         return (Kind => Cr.Wilson, others => <>);
      end if;
      return
        (Kind    => Cr.Bayes,
         Prior_A => Num (Piece (Args, '|', 7)),
         Prior_B => Num (Piece (Args, '|', 8)));
   end Method_Of;

   procedure Check_Row (Kind, Args, Vals : String) is
      Na : constant Natural := Natural (Num (Piece (Args, '|', 1)));
      Nb : constant Natural := Natural (Num (Piece (Args, '|', 2)));
      Ea : constant Real := Num (Piece (Args, '|', 3));
      Eb : constant Real := Num (Piece (Args, '|', 4));
      Cl : constant Real := Num (Piece (Args, '|', 5));
      M  : constant Cr.Ratio_Method := Method_Of (Args);
      Lo : constant Real := Num (Piece (Vals, ' ', 1));
      Hi : constant String := Piece (Vals, ' ', 2);
   begin
      if Kind = "ratio" then
         declare
            R : constant Cr.Ratio_Result :=
              Cr.Count_Ratio_Interval (Na, Nb, Ea, Eb, Cl, M);
         begin
            Assert (R.Success, "ratio fails " & Args);
            Assert (Close (R.Value.Low, Lo), "ratio low " & Args);
            if Hi = "none" then
               Assert (not R.Value.Has_High, "ratio high absent " & Args);
            else
               Assert
                 (R.Value.Has_High and then Close (R.Value.High, Num (Hi)),
                  "ratio high " & Args);
            end if;
         end;
      elsif Kind = "hardness" then
         declare
            R : constant Cr.Hardness_Result :=
              Cr.Hardness_Ratio_Interval (Na, Nb, Ea, Eb, Cl, M);
         begin
            Assert
              (R.Success
               and then Close (R.Value.Low, Lo)
               and then Close (R.Value.High, Num (Hi)),
               "hardness " & Args);
         end;
      else
         Assert (False, "unknown kind " & Kind);
      end if;
   end Check_Row;

   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      File : Ada.Text_IO.File_Type;
      Seen : Natural := 0;
   begin
      Ada.Text_IO.Open
        (File,
         Ada.Text_IO.In_File,
         Fixture_Reader.Fixture_Dir & "/../data/count_ratio.tsv");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               Check_Row
                 (Piece (Line, ASCII.HT, 1),
                  Piece (Line, ASCII.HT, 2),
                  Piece (Line, ASCII.HT, 3));
               Seen := Seen + 1;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Seen >= 40, "rows replayed");
   end Test_Replay;

   procedure Test_Absent (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Ex : constant Cr.Ratio_Method := (Kind => Cr.Exact, others => <>);
      R  : constant Cr.Ratio_Result :=
        Cr.Count_Ratio_Interval (5, 0, 1.0, 1.0, 0.9, Ex);
      H  : constant Cr.Hardness_Result :=
        Cr.Hardness_Ratio_Interval (5, 0, 1.0, 1.0, 0.9, Ex);
   begin
      Assert
        (R.Success and then not R.Value.Has_High and then R.Value.Low > 0.0,
         "b = 0 has no upper limit");
      Assert (H.Success and then H.Value.High = 1.0, "hardness high is 1");
   end Test_Absent;

   procedure Test_Errors (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Ex : constant Cr.Ratio_Method := (Kind => Cr.Exact, others => <>);
      By : constant Cr.Ratio_Method :=
        (Kind => Cr.Bayes, Prior_A => 0.0, Prior_B => 1.0);
      R  : Cr.Ratio_Result;
   begin
      R := Cr.Count_Ratio_Interval (0, 0, 1.0, 1.0, 0.9, Ex);
      Assert (not R.Success and then Image (R.Fault.Name) = "a", "a = b = 0");
      R := Cr.Count_Ratio_Interval (1, 1, 0.0, 1.0, 0.9, Ex);
      Assert
        (not R.Success and then Image (R.Fault.Name) = "exposure_a",
         "exposure_a");
      R := Cr.Count_Ratio_Interval (1, 1, 1.0, 1.0, 1.0, Ex);
      Assert (not R.Success and then Image (R.Fault.Name) = "cl", "cl");
      R := Cr.Count_Ratio_Interval (1, 1, 1.0, 1.0, 0.9, By);
      Assert
        (not R.Success and then Image (R.Fault.Name) = "prior_a", "prior_a");
      Assert
        (not Cr.Hardness_Ratio_Interval (1, 1, 1.0, -1.0, 0.9, Ex).Success,
         "exposure_soft");
   end Test_Errors;

   overriding
   procedure Register_Tests (T : in out Count_Ratio_Case) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Replay'Access, "Count ratio rows equal the reference");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Absent'Access, "A missing upper limit is not a number");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Errors'Access, "Invalid inputs give an error value");
   end Register_Tests;

   overriding
   function Name (T : Count_Ratio_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Count ratio");
   end Name;
end Count_Ratio_Tests;
