with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with AUnit.Assertions;
with Fixture_Reader;
with Fixture_Replay;
with Ricemath_Phys_Stats;
with Ricemath_Phys_Stats.Asymptotic;
with Ricemath_Phys_Stats.Float_Ops;
--  SPARK_Mode is Off: tests exercise IEEE arithmetic and nonfinite values.

package body Normal_Asymptotic_Tests
  with SPARK_Mode => Off
is
   use AUnit.Assertions;
   use Ada.Strings.Unbounded;
   generic
      type Real is digits <>;
      File_Name : String;
   package Type_Tests is
      procedure Check;
   end Type_Tests;
   package body Type_Tests is
      package A is new Ricemath_Phys_Stats.Asymptotic (Real);
      package N renames A.Gaussian;
      package Ops is new Ricemath_Phys_Stats.Float_Ops (Real);
      Data : constant Fixture_Replay.Case_Vectors.Vector :=
        Fixture_Replay.Cases (Fixture_Reader.Fixture_Dir & "/" & File_Name);
      function Arg (C : Fixture_Replay.Fixture_Case; N : Positive) return Real
      is
         S     : constant String := To_String (C.Args);
         First : Positive := S'First;
         Last  : Natural;
      begin
         for I in 1 .. N loop
            Last := Ada.Strings.Fixed.Index (S, ",", First);
            if Last = 0 then
               Last := S'Last + 1;
            end if;
            if I = N then
               return
                 Real (Fixture_Reader.Parse_Float (S (First .. Last - 1)));
            end if;
            First := Last + 1;
         end loop;
         raise Program_Error;
      end Arg;
      function Eval
        (C : Fixture_Replay.Fixture_Case) return Fixture_Replay.Outcome
      is
         F : constant String := To_String (C.Function_Name);
         R : N.Result;
         P : A.Pair_Result;
      begin
         if F = "p_value_from_q" or else F = "p_value_q_tilde" then
            P :=
              (if F = "p_value_from_q"
               then A.P_Value_From_Q (Arg (C, 1))
               else A.P_Value_Q_Tilde (Arg (C, 1), Arg (C, 2)));
            if not P.Success then
               return (Failed => True, Error => P.Fault, others => <>);
            end if;
            return
              (Count  => 2,
               Values =>
                 [1 => Long_Float (P.P), 2 => Long_Float (P.Z), others => 0.0],
               others => <>);
         elsif F = "normal_sf" then
            R := N.Normal_Sf (Arg (C, 1));
         elsif F = "normal_cdf" then
            R := N.Normal_Cdf (Arg (C, 1));
         elsif F = "z_from_p" then
            R := N.Z_From_P (Arg (C, 1));
         elsif F = "cls_from_q" then
            R := A.Cls_From_Q (Arg (C, 1), Arg (C, 2));
         else
            R := A.Expected_Cls_Limit (Arg (C, 1), Arg (C, 2), Arg (C, 3));
         end if;
         if not R.Success then
            return (Failed => True, Error => R.Fault, others => <>);
         end if;
         return
           (Count  => 1,
            Values => [1 => Long_Float (R.Value), others => 0.0],
            others => <>);
      end Eval;
      function Replay is new
        Fixture_Replay.Replay (Long_Float (Real'Model_Epsilon), Eval);
      procedure Rows (F : String; Count, Errors : Natural) is
         R          : constant Fixture_Replay.Report := Replay (Data, F);
         Error_Rows : Natural := 0;
      begin
         for C of Data loop
            if To_String (C.Function_Name) = F and then C.Error /= "-" then
               Error_Rows := Error_Rows + 1;
            end if;
         end loop;
         Assert (R.Rows = Count and then Error_Rows = Errors, F & " coverage");
         Assert (R.Failures = 0, F & " " & To_String (R.Message));
      end Rows;
      use type A.Pair_Result;
      type Reals is array (Positive range <>) of Real;
      procedure Normal_Properties is
         Last : Real := 1.0;
      begin
         for Z of Reals'(0.0, 0.1, 0.5, 1.0, 1.96, 3.0, 6.0) loop
            Assert
              (abs (N.Normal_Sf (Z).Value + N.Normal_Sf (-Z).Value - 1.0)
               <= 2.0 * Real'Model_Epsilon,
               "symmetry");
            Assert
              (N.Normal_Cdf (Z).Value = N.Normal_Sf (-Z).Value,
               "cdf reflection");
         end loop;
         for Z of Reals'(0.25, 1.0, 2.5, 5.0, 8.0) loop
            Assert
              (abs (N.Z_From_P (N.Normal_Sf (Z).Value).Value - Z)
               <= 32.0 * Real'Model_Epsilon * Z,
               "round trip");
         end loop;
         for Z of Reals'(-1.5, -0.25, 0.0, 0.25, 1.5, 6.0) loop
            Assert
              (N.Normal_Sf (Z).Value = N.Normal_Cdf (-Z).Value,
               "signed cdf symmetry");
            Assert
              (abs (N.Z_From_P (N.Normal_Sf (Z).Value).Value - Z)
               <= 64.0 * Real'Model_Epsilon * abs Z,
               "signed inverse round trip");
         end loop;
         if Real'Digits > 6 then
            for Z of Reals'(20.0, 30.0, 37.0) loop
               Assert
                 (abs (N.Z_From_P (N.Normal_Sf (Z).Value).Value - Z)
                  <= 1.0E-14 * Z,
                  "deep inverse round trip");
            end loop;
         else
            Assert
              (abs (N.Z_From_P (Real (Long_Float'(1.0E-30))).Value
                    - Real (Long_Float'(11.464024)))
               < 1.0E-4,
               "f32 tiny probability");
         end if;
         for P of Reals'(0.6, 0.75, 0.9, 0.999) loop
            Assert
              (N.Z_From_P (P).Value = -N.Z_From_P (1.0 - P).Value,
               "inverse reflection");
         end loop;
         for K in 0 .. (if Real'Digits > 6 then 75 else 24) loop
            declare
               P : constant Real := N.Normal_Sf (Real (K) * 0.5).Value;
            begin
               Assert (P > 0.0 and then P < Last, "monotone tail");
               Last := P;
            end;
         end loop;
         Assert (N.Normal_Sf (Ops.Infinity).Value = 0.0, "sf infinity");
         Assert (N.Normal_Cdf (-Ops.Infinity).Value = 0.0, "cdf -infinity");
         Assert (N.Normal_Sf (-Ops.Infinity).Value = 1.0, "sf -infinity");
         Assert (N.Normal_Cdf (Ops.Infinity).Value = 1.0, "cdf infinity");
      end Normal_Properties;
      procedure Asymptotic_Properties is
         Last                  : Real := 1.0;
         R, At_Boundary, Above : A.Pair_Result;
      begin
         Assert (A.P_Value_From_Q (25.0).Z = 5.0, "half chi square z");
         Assert
           (A.P_Value_From_Q (25.0).P = N.Normal_Sf (5.0).Value,
            "half chi square p");
         for Q of Reals'(0.0, 1.0, 4.0, 9.0, 25.0, 64.0) loop
            R := A.P_Value_From_Q (Q);
            Assert (R.P < Last, "q tail decreases");
            Last := R.P;
         end loop;
         for M of Reals'(0.5, 1.0, 2.0, 5.0) loop
            for Q of Reals'(0.0, M * M * 0.5, M * M) loop
               R := A.P_Value_Q_Tilde (Q, M);
               Assert (R = A.P_Value_From_Q (Q), "lower boundary branch");
            end loop;
            At_Boundary := A.P_Value_Q_Tilde (M * M, M);
            Above := A.P_Value_Q_Tilde (M * M * (1.0 + Real'Model_Epsilon), M);
            Assert
              (abs (Above.P - At_Boundary.P) <= 4.0 * Real'Model_Epsilon
               and then abs (Above.Z - At_Boundary.Z)
                        <= 4.0 * Real'Model_Epsilon,
               "boundary continuity");
            R := A.P_Value_Q_Tilde (2.0 * (M * M), M);
            Assert
              (R.Z = (3.0 * (M * M)) / (2.0 * M)
               and then R.P = N.Normal_Sf (R.Z).Value,
               "upper branch");
         end loop;
         Last := 2.0;
         for Qa of Reals'(0.0, 1.0, 4.0, 9.0, 25.0) loop
            declare
               V : constant Real := A.Cls_From_Q (4.0, Qa).Value;
            begin
               Assert
                 (V > 0.0 and then V <= 1.0 and then V < Last,
                  "CLs bounded and decreasing");
               Last := V;
            end;
         end loop;
         Last := 0.0;
         for Band in -2 .. 2 loop
            declare
               V : constant Real :=
                 A.Expected_Cls_Limit
                   (1.0, Real (Long_Float'(0.95)), Real (Band))
                   .Value;
            begin
               Assert (V > Last, "ordered bands");
               Assert
                 (A.Expected_Cls_Limit
                    (2.0, Real (Long_Float'(0.95)), Real (Band))
                    .Value
                  = 2.0 * V,
                  "sigma scaling");
               Last := V;
            end;
         end loop;
         Assert
           (abs (A.Expected_Cls_Limit (1.0, Real (Long_Float'(0.95)), 0.0)
                   .Value
                 - N.Z_From_P (Real (Long_Float'(0.025))).Value)
            <= 8.0 * Real'Model_Epsilon,
            "median normal quantile");
      end Asymptotic_Properties;
      procedure Check_Error (R : N.Result; Want : Ricemath_Phys_Stats.Error) is
         use type Ricemath_Phys_Stats.Error;
      begin
         Assert (not R.Success, "expected error");
         Assert (R.Fault = Want, "error kind, input name and full reason");
      end Check_Error;
      procedure Error_Properties is
         use Ricemath_Phys_Stats;
         P : A.Pair_Result;
      begin
         Check_Error
           (N.Normal_Sf (Ops.Not_A_Number), Invalid ("z", "must not be NaN"));
         Check_Error
           (N.Normal_Cdf (Ops.Not_A_Number), Invalid ("z", "must not be NaN"));
         for Bad of Reals'(0.0, -0.5) loop
            Check_Error (N.Z_From_P (Bad), Invalid ("p", "must be above 0"));
         end loop;
         Check_Error
           (N.Z_From_P (Ops.Not_A_Number), Invalid ("p", "must be finite"));
         Check_Error
           (N.Z_From_P (1.0),
            Invalid
              ("p", "must be at least the smallest normal value and below 1"));
         Check_Error
           (N.Z_From_P (Real'Model_Small * 0.5),
            Invalid
              ("p", "must be at least the smallest normal value and below 1"));
         P := A.P_Value_Q_Tilde (-1.0, 0.0);
         Assert
           (not P.Success
            and then P.Fault = Invalid ("q", "must be at least 0"),
            "q first");
         Check_Error
           (A.Cls_From_Q (-1.0, Ops.Not_A_Number),
            Invalid ("q", "must be at least 0"));
         Check_Error
           (A.Expected_Cls_Limit (0.0, Ops.Not_A_Number, Ops.Not_A_Number),
            Invalid ("sigma", "must be above 0"));
         Check_Error
           (A.Expected_Cls_Limit (1.0, 1.0, Ops.Not_A_Number),
            Invalid ("cl", "must be above 0 and below 1"));
         Check_Error
           (A.Expected_Cls_Limit (1.0, Ops.Infinity, 0.0),
            Invalid ("cl", "must be finite"));
         Check_Error
           (A.Expected_Cls_Limit (1.0, 0.5, Ops.Infinity),
            Invalid ("n_sigma", "must be finite"));
         P := A.P_Value_Q_Tilde (Real'Last, Real'Model_Small);
         Assert
           (not P.Success
            and then P.Fault
                     = No_Value_Error
                         ("the boundary-adjusted significance is not finite"),
            "overflow");
         Check_Error
           (A.Cls_From_Q (Real'Last, 0.0),
            No_Value_Error
              ("the CLs denominator is below the smallest normal value"));
         Check_Error
           (A.Expected_Cls_Limit (1.0, 0.5, -100.0),
            No_Value_Error
              ("the expected-limit p-value is outside the normal range"));
         Check_Error
           (A.Expected_Cls_Limit (Real'Last, Real (Long_Float'(0.95)), 0.0),
            No_Value_Error ("the expected limit is not finite"));
      end Error_Properties;
      procedure Check is
      begin
         Rows ("normal_sf", (if Real'Digits > 6 then 20 else 16), 1);
         Rows ("normal_cdf", (if Real'Digits > 6 then 13 else 11), 1);
         Rows ("z_from_p", 23, (if Real'Digits > 6 then 7 else 10));
         Rows ("p_value_from_q", (if Real'Digits > 6 then 23 else 21), 3);
         Rows ("p_value_q_tilde", (if Real'Digits > 6 then 23 else 19), 3);
         Rows ("cls_from_q", 12, 3);
         Rows ("expected_cls_limit", 12, 3);
         Error_Properties;
         Normal_Properties;
         Asymptotic_Properties;
      end Check;
   end Type_Tests;
   package Float_Tests is new Type_Tests (Float, "cases_f32.tsv");
   package Long_Tests is new Type_Tests (Long_Float, "cases.tsv");
   procedure Test_All (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Float_Tests.Check;
      Long_Tests.Check;
   end Test_All;
   overriding
   procedure Register_Tests (T : in out Normal_Asymptotic_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine
        (T, Test_All'Access, "f64/f32 fixtures and Rust properties");
   end Register_Tests;
   overriding
   function Name (T : Normal_Asymptotic_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Normal and asymptotic");
   end Name;
end Normal_Asymptotic_Tests;
