with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Phys_Stats;
with Ricemath_Phys_Stats.Beta;
with Ricemath_Phys_Stats.Cash;
with Ricemath_Phys_Stats.Fraction;
--  SPARK_Mode is Off: tests compare IEEE float values.

package body Fraction_Cash_Tests
  with SPARK_Mode => Off
is
   use AUnit.Assertions;
   use Ricemath_Phys_Stats;

   subtype Real is Long_Float;
   package Bt is new Ricemath_Phys_Stats.Beta (Real);
   package Fr is new Ricemath_Phys_Stats.Fraction (Real);
   package Ch is new Ricemath_Phys_Stats.Cash (Real);

   function Close (Got, Want, Rel, Abs_Tol : Real) return Boolean
   is (abs (Got - Want) <= Abs_Tol + Rel * abs Want);

   function Num (S : String) return Real
   is (Fixture_Reader.Parse_Float (S));

   --  Splits S at Sep; the Index-th piece (1-based).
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

   function Pieces (S : String; Sep : Character) return Natural
   is (Ada.Strings.Fixed.Count (S, [1 => Sep]) + 1);

   function Counts_Of (S : String) return Ch.Count_Array is
      R : Ch.Count_Array (1 .. Pieces (S, ' '));
   begin
      for I in R'Range loop
         R (I) := Natural (Num (Piece (S, ' ', I)));
      end loop;
      return R;
   end Counts_Of;

   function Reals_Of (S : String) return Ch.Real_Array is
      R : Ch.Real_Array (1 .. Pieces (S, ' '));
   begin
      for I in R'Range loop
         R (I) := Num (Piece (S, ' ', I));
      end loop;
      return R;
   end Reals_Of;

   procedure Check_Row (Kind, Args, Vals : String) is
      function A (I : Positive) return String
      is (Piece (Args, '|', I));
      function V (I : Positive) return Real
      is (Num (Piece (Vals, ' ', I)));
      function K return Natural
      is (Natural (Num (A (1))));
      function N return Natural
      is (Natural (Num (A (2))));
      R  : Bt.Result;
      Rm : Fr.Result;
      Iv : Fr.Interval_Result;
      Cr : Ch.Result;
      Mr : Ch.Moments_Result;
   begin
      if Kind = "beta_cdf" then
         R := Bt.Beta_Cdf (Num (A (1)), Num (A (2)), Num (A (3)));
         Assert
           (R.Success and then Close (R.Value, V (1), 1.0E-9, 1.0E-14),
            Kind & " " & Args);
      elsif Kind = "beta_quantile" then
         R := Bt.Beta_Quantile (Num (A (1)), Num (A (2)), Num (A (3)));
         Assert
           (R.Success and then Close (R.Value, V (1), 1.0E-12, 1.0E-14),
            Kind & " " & Args);
      elsif Kind = "bayes" then
         Iv :=
           Fr.Fraction_Interval_Bayes
             (K, N, Num (A (3)), Num (A (4)), Num (A (5)));
         Assert
           (Iv.Success
            and then Close (Iv.Value.Low, V (1), 1.0E-11, 1.0E-14)
            and then Close (Iv.Value.High, V (2), 1.0E-11, 1.0E-14),
            Kind & " " & Args);
      elsif Kind = "median" then
         Rm := Fr.Fraction_Median_Bayes (K, N, Num (A (3)), Num (A (4)));
         Assert
           (Rm.Success and then Close (Rm.Value, V (1), 1.0E-11, 1.0E-14),
            Kind & " " & Args);
      elsif Kind = "exact" or else Kind = "wilson" then
         Iv :=
           (if Kind = "exact"
            then Fr.Fraction_Interval_Exact (K, N, Num (A (3)))
            else Fr.Fraction_Interval_Wilson (K, N, Num (A (3))));
         Assert
           (Iv.Success
            and then Close (Iv.Value.Low, V (1), 1.0E-10, 1.0E-14)
            and then Close (Iv.Value.High, V (2), 1.0E-10, 1.0E-14),
            Kind & " " & Args);
      elsif Kind = "cash" or else Kind = "cstat" then
         Cr :=
           (if Kind = "cash"
            then Ch.Cash (Counts_Of (A (1)), Reals_Of (A (2)))
            else Ch.Cstat (Counts_Of (A (1)), Reals_Of (A (2))));
         Assert
           (Cr.Success and then Close (Cr.Value, V (1), 1.0E-13, 1.0E-13),
            Kind & " " & Args);
      elsif Kind = "cstat_expected" then
         Mr := Ch.Cstat_Expected ([Num (A (1))]);
         Assert
           (Mr.Success
            and then Close (Mr.Value.Mean, V (1), 1.0E-9, 1.0E-12)
            and then Close (Mr.Value.Variance, V (2), 1.0E-9, 1.0E-12),
            Kind & " " & Args);
      elsif Kind = "wstat" then
         Cr :=
           Ch.Wstat
             (Counts_Of (A (1)),
              Counts_Of (A (2)),
              Num (A (3)),
              Reals_Of (A (4)));
         Assert
           (Cr.Success and then Close (Cr.Value, V (1), 1.0E-12, 1.0E-12),
            Kind & " " & Args);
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
         Fixture_Reader.Fixture_Dir & "/../data/fraction_cash.tsv");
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

   procedure Test_Errors (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Cr : Ch.Result;
   begin
      Assert (not Bt.Beta_Cdf (1.5, 1.0, 1.0).Success, "x above 1");
      Assert (Image (Bt.Beta_Cdf (1.5, 1.0, 1.0).Fault.Name) = "x", "x name");
      Assert (not Bt.Beta_Quantile (0.0, 1.0, 1.0).Success, "p is 0");
      Assert
        (not Fr.Fraction_Interval_Bayes (5, 4, 0.9, 1.0, 1.0).Success,
         "k > n");
      Assert (not Fr.Fraction_Median_Bayes (1, 0, 1.0, 1.0).Success, "n = 0");
      Assert (not Fr.Fraction_Interval_Exact (1, 2, 1.0).Success, "cl = 1");
      Assert (not Fr.Fraction_Interval_Wilson (1, 2, 0.0).Success, "cl = 0");
      Cr := Ch.Cash ([1], [0.0]);
      Assert (not Cr.Success and then Cr.Fault.Kind = No_Value, "zero model");
      Assert (not Ch.Cstat ([1, 2], [1.0]).Success, "length");
      Assert (not Ch.Cstat_Expected ([-1.0]).Success, "negative model");
      Assert (not Ch.Wstat ([1], [1, 2], 1.0, [1.0]).Success, "off length");
   end Test_Errors;

   overriding
   procedure Register_Tests (T : in out Fraction_Cash_Case) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Replay'Access, "Fraction and Cash rows equal the reference");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Errors'Access, "Invalid inputs give an error value");
   end Register_Tests;

   overriding
   function Name (T : Fraction_Cash_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Fraction and Cash");
   end Name;
end Fraction_Cash_Tests;
