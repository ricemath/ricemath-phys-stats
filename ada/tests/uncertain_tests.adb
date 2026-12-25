with Ada.Strings.Unbounded;
with Ada.Numerics.Long_Elementary_Functions;
with Ada.Text_IO;
with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Phys_Stats;
with Ricemath_Phys_Stats.Asymptotic;
with Ricemath_Phys_Stats.Limits;
with Ricemath_Phys_Stats.Onoff;
with Ricemath_Phys_Stats.Uncertain;
--  SPARK_Mode is Off: tests compare IEEE float values and representations.

package body Uncertain_Tests
  with SPARK_Mode => Off
is
   use AUnit.Assertions;
   use Ada.Strings.Unbounded;

   package U is new Ricemath_Phys_Stats.Uncertain (Long_Float);
   package A is new Ricemath_Phys_Stats.Asymptotic (Long_Float);
   package O is new Ricemath_Phys_Stats.Onoff (Long_Float);
   package L is new Ricemath_Phys_Stats.Limits (Long_Float);
   use type U.Note_Kind;

   Tol : constant Long_Float := 1.0E-9;

   function Near (Got, Want : Long_Float) return Boolean
   is (abs (Got - Want) <= Tol * (abs Want + 1.0E-300));

   function Same_Bits (X, Y : Long_Float) return Boolean
   is (X = Y and then (X /= 0.0 or else (1.0 / X > 0.0) = (1.0 / Y > 0.0)));

   type Fields is array (1 .. 6) of Unbounded_String;

   --  Split one tab-separated line; the unused fields stay empty.
   function Split (Line : String; Sep : Character) return Fields is
      Result : Fields;
      Index  : Positive := 1;
   begin
      for C of Line loop
         if C = Sep and then Index < Fields'Last then
            Index := Index + 1;
         else
            Append (Result (Index), C);
         end if;
      end loop;
      return Result;
   end Split;

   function F (S : Unbounded_String) return Long_Float
   is (Fixture_Reader.Parse_Float (To_String (S)));

   --  The reference file lives in tests/data of the repository.
   Reference : constant String := "tests/data/uncertain_reference.tsv";

   procedure Each_Row
     (Name : String; Visit : not null access procedure (R : Fields))
   is
      File  : Ada.Text_IO.File_Type;
      Found : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Reference);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            Row  : constant Fields := Split (Line, ASCII.HT);
         begin
            if Line'Length > 0
              and then Line (Line'First) /= '#'
              and then To_String (Row (1)) = Name
            then
               Found := Found + 1;
               Visit (Row);
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Found > 0, "reference rows for " & Name);
   end Each_Row;

   procedure Test_Cls_From_Q (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      procedure Visit (R : Fields) is
         In_Q  : constant Fields := Split (To_String (R (3)), ';');
         Grad  : constant Fields := Split (To_String (R (5)), ';');
         Q     : constant Long_Float := F (In_Q (1));
         Qa    : constant Long_Float := F (In_Q (2));
         Plain : constant A.Result := A.Cls_From_Q (Q, Qa);
         V     : constant U.Measured_Result :=
           U.Cls_From_Q ((Q, 0.01), (Qa, 0.02));
      begin
         if To_String (R (2)) = "0" then
            Assert (V.Success, "cls_from_q available");
            Assert (Near (V.Value, F (R (4))), "reference value");
            Assert (Near (V.Gradient (1), F (Grad (1))), "reference d/dq");
            Assert (Near (V.Gradient (2), F (Grad (2))), "reference d/dqa");
            Assert
              (Same_Bits (V.Value, Plain.Value), "bits of the plain value");
         end if;
      end Visit;
   begin
      Each_Row ("cls_from_q", Visit'Access);
   end Test_Cls_From_Q;

   procedure Test_Li_Ma_Z (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      procedure Visit (R : Fields) is
         Counts : constant Fields := Split (To_String (R (2)), ':');
         N_On   : constant Natural := Natural (F (Counts (1)));
         N_Off  : constant Natural := Natural (F (Counts (2)));
         Alpha  : constant Long_Float := F (R (3));
         Plain  : constant O.Result := O.Li_Ma_Z (N_On, N_Off, Alpha);
         V      : constant U.Measured_Result :=
           U.Li_Ma_Z (N_On, N_Off, (Alpha, 0.01));
      begin
         Assert (V.Success, "li_ma_z available");
         Assert (Near (V.Value, F (R (4))), "reference value");
         Assert (Near (V.Gradient (1), F (R (5))), "reference slope");
         Assert (Same_Bits (V.Value, Plain.Value), "bits of the plain value");
      end Visit;
   begin
      Each_Row ("li_ma_z", Visit'Access);
   end Test_Li_Ma_Z;

   procedure Test_Lower_Limit (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Step  : constant Long_Float := 1.0E-6;
      Plain : constant L.Result := L.Lower_Limit (4, 0.9);
      V     : constant U.Measured_Result := U.Lower_Limit (4, (0.9, 0.01));
      Hi    : constant L.Result := L.Lower_Limit (4, 0.9 + Step);
      Lo    : constant L.Result := L.Lower_Limit (4, 0.9 - Step);
      Edge  : constant U.Measured_Result := U.Lower_Limit (4, (0.99, 0.01));
      Zero  : constant U.Measured_Result := U.Lower_Limit (0, (0.9, 0.01));
   begin
      Assert (V.Success and then Plain.Success, "lower_limit available");
      Assert (Same_Bits (V.Value, Plain.Value), "bits of the plain value");
      Assert
        (abs (V.Gradient (1) - (Hi.Value - Lo.Value) / (2.0 * Step))
         <= 1.0E-5 * abs V.Gradient (1),
         "slope equals the finite difference");
      Assert (Near (V.Std_Dev, abs V.Gradient (1) * 0.01), "std_dev");
      Assert
        (Edge.Success and then Edge.Note.Kind = U.Near_Limit,
         "near_limit near cl = 1");
      Assert
        (Zero.Success and then Zero.Value = 0.0 and then Zero.Std_Dev = 0.0,
         "n = 0 is constant zero");
   end Test_Lower_Limit;

   procedure Test_Cases (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Corr      : constant U.Correlation := [[1.0, 0.5], [0.5, 1.0]];
      Plain     : constant U.Measured_Result :=
        U.Cls_From_Q ((2.0, 0.1), (6.0, 0.2));
      Corr_R    : constant U.Measured_Result :=
        U.Cls_From_Q ((2.0, 0.1), (6.0, 0.2), Corr);
      G         : constant U.Gradient_Array := Corr_R.Gradient;
      Want      : constant Long_Float :=
        Ada.Numerics.Long_Elementary_Functions.Sqrt
          ((G (1) * 0.1)
           **2
           + (G (2) * 0.2)**2
           + 2.0 * 0.5 * G (1) * 0.1 * G (2) * 0.2);
      Seam      : constant U.Measured_Result :=
        U.Cls_From_Q ((0.0, 0.1), (6.0, 0.2));
      Exact     : constant U.Measured_Result :=
        U.Cls_From_Q ((0.0, 0.0), (6.0, 0.0));
      Near_Zero : constant U.Measured_Result :=
        U.Cls_From_Q ((0.1, 0.1), (6.0, 0.2));
      Bad       : constant U.Measured_Result :=
        U.Cls_From_Q ((2.0, 0.1), (6.0, 0.2), [[1.0, 2.0], [2.0, 1.0]]);
   begin
      Assert (Plain.Success and then Corr_R.Success, "cases available");
      Assert
        (Near (Corr_R.Std_Dev, Want), "variance has the correlation term");
      Assert (Corr_R.Std_Dev > Plain.Std_Dev, "positive correlation adds");
      Assert (not Seam.Success, "slope at q = 0 is unavailable");
      Assert (not Exact.Success, "the gradient is promised, so also exact");
      Assert
        (Near_Zero.Success and then Near_Zero.Note.Kind = U.Near_Limit,
         "near_limit near q = 0");
      Assert (not Bad.Success, "invalid correlation is refused");
   end Test_Cases;

   overriding
   procedure Register_Tests (T : in out Uncertain_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Cls_From_Q'Access, "cls_from_q reference");
      Register_Routine (T, Test_Li_Ma_Z'Access, "li_ma_z reference");
      Register_Routine (T, Test_Lower_Limit'Access, "lower_limit");
      Register_Routine (T, Test_Cases'Access, "correlated, seam, near limit");
   end Register_Tests;

   overriding
   function Name (T : Uncertain_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Uncertain");
   end Name;
end Uncertain_Tests;
