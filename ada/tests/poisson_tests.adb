with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with AUnit.Assertions;
with Fixture_Reader;
with Fixture_Replay;
with Ricemath_Phys_Stats;
with Ricemath_Phys_Stats.Float_Ops;
with Ricemath_Phys_Stats.Poisson;
--  SPARK_Mode is Off: tests compare IEEE float values.

package body Poisson_Tests
  with SPARK_Mode => Off
is
   use AUnit.Assertions;
   use Ada.Strings.Unbounded;
   use Ricemath_Phys_Stats;

   generic
      type Real is digits <>;
      File_Name : String;
   package Type_Tests is
      procedure Check;
   end Type_Tests;

   package body Type_Tests is
      package P is new Ricemath_Phys_Stats.Poisson (Real);
      package Ops is new Ricemath_Phys_Stats.Float_Ops (Real);
      Data : constant Fixture_Replay.Case_Vectors.Vector :=
        Fixture_Replay.Cases (Fixture_Reader.Fixture_Dir & "/" & File_Name);

      function Arg (C : Fixture_Replay.Fixture_Case; N : Positive) return Real
      is
         S     : constant String := To_String (C.Args);
         Comma : constant Natural := Ada.Strings.Fixed.Index (S, ",");
      begin
         if N = 1 then
            return
              Real (Fixture_Reader.Parse_Float (S (S'First .. Comma - 1)));
         end if;
         return Real (Fixture_Reader.Parse_Float (S (Comma + 1 .. S'Last)));
      end Arg;

      function Eval
        (C : Fixture_Replay.Fixture_Case) return Fixture_Replay.Outcome
      is
         F : constant String := To_String (C.Function_Name);
         --  Counts above Max_Count are rejected: pass them through as-is.
         N : constant Natural :=
           Natural (Long_Float'(Long_Float (Arg (C, 1))));
         M : constant Real := Arg (C, 2);
         R : constant P.Result :=
           (if F = "poisson_pmf"
            then P.Poisson_Pmf (N, M)
            elsif F = "poisson_cdf"
            then P.Poisson_Cdf (N, M)
            else P.Poisson_Sf (N, M));
      begin
         return
           (if R.Success
            then
              (Count  => 1,
               Values => [1 => Long_Float (R.Value), others => 0.0],
               others => <>)
            else (Failed => True, Error => R.Fault, others => <>));
      end Eval;

      function Replay is new
        Fixture_Replay.Replay (Long_Float (Real'Model_Epsilon), Eval);

      procedure Check_Rows (F : String) is
         R : constant Fixture_Replay.Report := Replay (Data, F);
      begin
         Assert (R.Failures = 0, F & " " & To_String (R.Message));
      end Check_Rows;

      function Close
        (A : Real; B : Long_Float; Rel : Long_Float) return Boolean
      is (abs (Long_Float (A) - B) <= Rel * abs B);

      procedure Check is
         E2  : constant Long_Float := 0.1353352832366127;
         Fac : Long_Float := 1.0;
         Cum : Long_Float := 0.0;
         Pk  : Long_Float;
         --  Bounds: the Rust f64 test values; in f32 a relative 2e-5.
         function Rel (B : Long_Float) return Long_Float
         is (if Real'Digits > 6 then B else 2.0E-5);
      begin
         Check_Rows ("poisson_pmf");
         Check_Rows ("poisson_cdf");
         Check_Rows ("poisson_sf");
         --  Rust test small_cases_by_hand: P(N=k;2) = 2^k exp(-2) / k!
         for K in 0 .. 29 loop
            if K > 0 then
               Fac := Fac * (2.0 / Long_Float (K));
            end if;
            Pk := Fac * E2;
            Cum := Cum + Pk;
            Assert
              (Close (P.Poisson_Pmf (K, 2.0).Value, Pk, Rel (1.0E-13)),
               "pmf by hand");
            Assert
              (Close (P.Poisson_Cdf (K, 2.0).Value, Cum, Rel (1.0E-14)),
               "cdf by hand");
            if K < 6 then
               Assert
                 (Close
                    (P.Poisson_Sf (K + 1, 2.0).Value,
                     1.0 - Cum,
                     Rel (1.0E-13)),
                  "sf by hand");
            end if;
         end loop;
         --  Rust test edges_and_inputs.
         Assert (P.Poisson_Pmf (3, 0.0).Value = 0.0, "pmf mu 0");
         Assert (P.Poisson_Cdf (0, 0.0).Value = 1.0, "cdf mu 0");
         Assert (P.Poisson_Sf (2, 0.0).Value = 0.0, "sf mu 0");
         Assert (P.Poisson_Sf (0, 3.0).Value = 1.0, "sf n 0");
         Assert
           (P.Poisson_Pmf (Max_Count + 1, 1.0).Fault.Kind = Invalid_Input
            and then Image (P.Poisson_Pmf (Max_Count + 1, 1.0).Fault.Name)
                     = "n",
            "n name");
         Assert (Image (P.Poisson_Cdf (1, -1.0).Fault.Name) = "mu", "mu <0");
         Assert
           (Image (P.Poisson_Sf (1, Ops.Not_A_Number).Fault.Name) = "mu",
            "mu NaN");
         --  Rust tests lower_sum_from_zero and upper_sum_stops_at_the_largest.
         Assert (P.Lower (0, 0.0) = 1.0, "lower from zero has one term");
         Assert (P.Upper (P.Wide_Count'Last, 1.0) = 0.0, "upper at the top");
      end Check;
   end Type_Tests;

   package Float_Tests is new Type_Tests (Float, "cases_f32.tsv");
   package Long_Tests is new Type_Tests (Long_Float, "cases.tsv");
   package Long_P is new Ricemath_Phys_Stats.Poisson (Long_Float);

   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Float_Tests.Check;
      Long_Tests.Check;
   end Test_Replay;

   --  Rust test bd0_at_the_series_boundary: bd0(1305, 1595) = 290 -
   --  1305 ln(11/9), with ln(11/9) = 2 sum 1/((2j+1) 10^(2j+1)). The Rust
   --  test checks the bits with 128-bit integers; this port checks 64 eps.
   procedure Test_Bd0 (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      L, Pw : Long_Float := 0.0;
      Want  : Long_Float;
   begin
      Pw := 0.1;
      for J in 0 .. 15 loop
         L := L + 2.0 * Pw / Long_Float (2 * J + 1);
         Pw := Pw * 0.01;
      end loop;
      Want := 290.0 - 1305.0 * L;
      Assert
        (abs (Long_P.Bd0 (1305.0, 1595.0) - Want)
         <= 64.0 * Long_Float'Model_Epsilon * Want,
         "bd0 at the series boundary");
   end Test_Bd0;

   overriding
   procedure Register_Tests (T : in out Poisson_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine
        (T, Test_Replay'Access, "f64/f32 replay and Rust tests");
      Register_Routine (T, Test_Bd0'Access, "bd0 at the series boundary");
   end Register_Tests;

   overriding
   function Name (T : Poisson_Case) return AUnit.Message_String
   is (AUnit.Format ("Poisson"));
end Poisson_Tests;
