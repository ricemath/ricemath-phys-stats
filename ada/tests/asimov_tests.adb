with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with Ada.Unchecked_Conversion;
with Interfaces;
with AUnit.Assertions;
with Fixture_Reader;
with Fixture_Replay;
with Ricemath_Phys_Stats;
with Ricemath_Phys_Stats.Asimov;
with Ricemath_Phys_Stats.Asymptotic;
with Ricemath_Phys_Stats.Float_Ops;
--  SPARK_Mode is Off: tests compare IEEE float values and representations.

package body Asimov_Tests
  with SPARK_Mode => Off
is
   use AUnit.Assertions;
   use Ada.Strings.Unbounded;
   use Ricemath_Phys_Stats;
   generic
      type Real is digits <>;
      type Word is mod <>;
      File_Name : String;
   package Type_Tests is
      procedure Check;
      procedure Check_Normal_Asymptotic;
   end Type_Tests;
   package body Type_Tests is
      package API is new Ricemath_Phys_Stats.Asimov (Real);
      package Ops is new Ricemath_Phys_Stats.Float_Ops (Real);
      use API;
      package A is new Ricemath_Phys_Stats.Asymptotic (Real);
      package N renames A.Gaussian;
      use type A.Pair_Result;
      Data    : constant Fixture_Replay.Case_Vectors.Vector :=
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
         R : Result;
         P : A.Pair_Result;
         function Scalar (R : N.Result) return Fixture_Replay.Outcome
         is (if R.Success
             then
               (Count  => 1,
                Values => [1 => Long_Float (R.Value), others => 0.0],
                others => <>)
             else (Failed => True, Error => R.Fault, others => <>));
      begin
         if F = "p_value_from_q" or else F = "p_value_q_tilde" then
            P :=
              (if F = "p_value_from_q"
               then A.P_Value_From_Q (Arg (C, 1))
               else A.P_Value_Q_Tilde (Arg (C, 1), Arg (C, 2)));
            return
              (if P.Success
               then
                 (Count  => 2,
                  Values =>
                    [Long_Float (P.P), Long_Float (P.Z), others => 0.0],
                  others => <>)
               else (Failed => True, Error => P.Fault, others => <>));
         elsif F = "normal_sf" then
            return Scalar (N.Normal_Sf (Arg (C, 1)));
         elsif F = "normal_cdf" then
            return Scalar (N.Normal_Cdf (Arg (C, 1)));
         elsif F = "z_from_p" then
            return Scalar (N.Z_From_P (Arg (C, 1)));
         elsif F = "cls_from_q" then
            return Scalar (A.Cls_From_Q (Arg (C, 1), Arg (C, 2)));
         elsif F = "expected_cls_limit" then
            return
              Scalar
                (A.Expected_Cls_Limit (Arg (C, 1), Arg (C, 2), Arg (C, 3)));
         elsif F = "asimov_discovery_z" then
            R := Asimov_Discovery_Z (Arg (C, 1), Arg (C, 2));
         elsif F = "asimov_exclusion_z" then
            R := Asimov_Exclusion_Z (Arg (C, 1), Arg (C, 2));
         else
            R := Asimov_Discovery_Z_Unc (Arg (C, 1), Arg (C, 2), Arg (C, 3));
         end if;
         if R.Success then
            return
              (Failed => False,
               Count  => 1,
               Values => [1 => Long_Float (R.Value), others => 0.0],
               others => <>);
         end if;
         return (Failed => True, Error => R.Fault, others => <>);
      end Eval;
      function Replay is new
        Fixture_Replay.Replay (Long_Float (Real'Model_Epsilon), Eval);
      procedure Check_Rows (F : String; Rows, Errors : Natural) is
         R          : constant Fixture_Replay.Report := Replay (Data, F);
         Error_Rows : Natural := 0;
      begin
         for C of Data loop
            if To_String (C.Function_Name) = F and then C.Error /= "-" then
               Error_Rows := Error_Rows + 1;
            end if;
         end loop;
         Assert (R.Rows = Rows and then Error_Rows = Errors, F & " coverage");
         Assert (R.Failures = 0, F & " " & To_String (R.Message));
      end Check_Rows;
      procedure Check_Error (R : Result; Expected : Error) is
      begin
         Assert (not R.Success, "expected " & Display (Expected));
         Assert (R.Fault = Expected, "error kind, input and reason");
      end Check_Error;
      type Reals is array (Positive range <>) of Real;
      type Pair is record
         S, B : Real;
      end record;
      type Pairs is array (Positive range <>) of Pair;
      Samples : constant Pairs :=
        [(0.0, 1.0),
         (1.0E-8, 100.0),
         (1.0, 1.0),
         (5.0, 10.0),
         (10.0, 3.0),
         (1.0E-4, 100.0)];
      function Bits is new Ada.Unchecked_Conversion (Real, Word);
      procedure Check is
      begin
         Check_Rows ("asimov_discovery_z", 22, 7);
         Check_Rows ("asimov_discovery_z_unc", 19, 4);
         Check_Rows ("asimov_exclusion_z", 15, 3);
         for P of Samples loop
            for Sigma of Reals'(0.0, Real'Model_Small) loop
               declare
                  Plain : constant Result := Asimov_Discovery_Z (P.S, P.B);
                  Unc   : constant Result :=
                    Asimov_Discovery_Z_Unc (P.S, P.B, Sigma);
               begin
                  Assert
                    (Plain.Success
                     and then Unc.Success
                     and then Bits (Plain.Value) = Bits (Unc.Value),
                     "zero or underflow uncertainty bits");
               end;
            end loop;
         end loop;
         Check_Error
           (Asimov_Discovery_Z_Unc (-1.0, 0.0, -1.0),
            Invalid ("s", "must be at least 0"));
         Check_Error
           (Asimov_Discovery_Z_Unc (0.0, 0.0, -1.0),
            Invalid ("b", "must be above 0"));
         Check_Error
           (Asimov_Discovery_Z_Unc (0.0, 1.0, -1.0),
            Invalid ("sigma_b", "must be at least 0"));
         Check_Error
           (Asimov_Discovery_Z (Ops.Not_A_Number, 0.0),
            Invalid ("s", "must be finite"));
         Check_Error
           (Asimov_Exclusion_Z (0.0, Ops.Infinity),
            Invalid ("b", "must be finite"));
         Check_Error
           (Asimov_Discovery_Z_Unc (0.0, 1.0, Ops.Infinity),
            Invalid ("sigma_b", "must be finite"));
         Check_Error
           (Asimov_Discovery_Z (Real'Last, Real'Model_Small),
            No_Value_Error ("s / b is not finite"));
         Check_Error
           (Asimov_Exclusion_Z (Real'Last, Real'Model_Small),
            No_Value_Error ("s / b is not finite"));
         Check_Error
           (Asimov_Discovery_Z (Real'Last, 1.0),
            No_Value_Error ("the significance is not finite"));
         Check_Error
           (Asimov_Exclusion_Z (Real'Last, 1.0),
            No_Value_Error ("the significance is not finite"));
      end Check;
      Eps     : constant Real := Real'Model_Epsilon;
      procedure Near (X, Y, Bound : Real) is
      begin
         Assert (abs (X - Y) <= Bound, "numeric property");
      end Near;
      procedure Normal_Properties is
         Last, P : Real := 1.0;
      begin
         for Z of Reals'(0.0, 0.1, 0.5, 1.0, 1.96, 3.0, 6.0) loop
            Near
              (N.Normal_Sf (Z).Value + N.Normal_Sf (-Z).Value, 1.0, 2.0 * Eps);
            Near (N.Normal_Cdf (Z).Value, N.Normal_Sf (-Z).Value, 0.0);
         end loop;
         for Z of Reals'(0.25, 1.0, 2.5, 5.0, 8.0, 20.0, 37.0) loop
            if Real'Digits > 6 or else Z <= 8.0 then
               Near
                 (N.Z_From_P (N.Normal_Sf (Z).Value).Value,
                  Z,
                  (if Real'Digits > 6 then 1.0E-14 else 32.0 * Eps) * Z);
            end if;
         end loop;
         if Real'Digits <= 6 then
            Near
              (N.Z_From_P (Real (Long_Float'(1.0E-30))).Value,
               Real (Long_Float'(11.464024)),
               1.0E-4);
         end if;
         for P of Reals'(0.6, 0.75, 0.9, 0.999) loop
            Near (N.Z_From_P (P).Value, -N.Z_From_P (1.0 - P).Value, 0.0);
         end loop;
         for K in 0 .. (if Real'Digits > 6 then 75 else 24) loop
            P := N.Normal_Sf (Real (K) * 0.5).Value;
            Assert (P > 0.0 and then P < Last, "monotone tail");
            Last := P;
         end loop;
      end Normal_Properties;
      procedure Asymptotic_Properties is
         Last, V               : Real := 1.0;
         R, At_Boundary, Above : A.Pair_Result;
         Cl                    : constant Real := Real (Long_Float'(0.95));
      begin
         Near (A.P_Value_From_Q (25.0).Z, 5.0, 0.0);
         Near (A.P_Value_From_Q (25.0).P, N.Normal_Sf (5.0).Value, 0.0);
         for Q of Reals'(0.0, 1.0, 4.0, 9.0, 25.0, 64.0) loop
            R := A.P_Value_From_Q (Q);
            Assert (R.P < Last, "q tail decreases");
            Last := R.P;
         end loop;
         for M of Reals'(0.5, 1.0, 2.0, 5.0) loop
            for Q of Reals'(0.0, M * M * 0.5, M * M) loop
               Assert
                 (A.P_Value_Q_Tilde (Q, M) = A.P_Value_From_Q (Q),
                  "lower boundary branch");
            end loop;
            At_Boundary := A.P_Value_Q_Tilde (M * M, M);
            Above := A.P_Value_Q_Tilde (M * M * (1.0 + Eps), M);
            Near (Above.P, At_Boundary.P, 4.0 * Eps);
            Near (Above.Z, At_Boundary.Z, 4.0 * Eps);
            R := A.P_Value_Q_Tilde (2.0 * (M * M), M);
            Near (R.Z, (3.0 * (M * M)) / (2.0 * M), 0.0);
            Near (R.P, N.Normal_Sf (R.Z).Value, 0.0);
         end loop;
         Last := 2.0;
         for Qa of Reals'(0.0, 1.0, 4.0, 9.0, 25.0) loop
            V := A.Cls_From_Q (4.0, Qa).Value;
            Assert (V > 0.0 and then V <= 1.0 and then V < Last, "CLs order");
            Last := V;
         end loop;
         Last := 0.0;
         for Band in -2 .. 2 loop
            V := A.Expected_Cls_Limit (1.0, Cl, Real (Band)).Value;
            Assert (V > Last, "ordered bands");
            Near
              (A.Expected_Cls_Limit (2.0, Cl, Real (Band)).Value,
               2.0 * V,
               0.0);
            Last := V;
         end loop;
         Near
           (A.Expected_Cls_Limit (1.0, Cl, 0.0).Value,
            N.Z_From_P (Real (Long_Float'(0.025))).Value,
            4.0 * Eps);
      end Asymptotic_Properties;
      procedure Error_Properties is
         use Ricemath_Phys_Stats;
         procedure Bad (Fault : Error; Name : String := "") is
         begin
            Assert
              ((if Name = ""
                then Fault.Kind = No_Value
                else
                  Fault.Kind = Invalid_Input
                  and then Image (Fault.Name) = Name),
               "error kind and input order");
         end Bad;
      begin
         Bad (A.P_Value_Q_Tilde (-1.0, 0.0).Fault, "q");
         Bad (A.Cls_From_Q (-1.0, Ops.Not_A_Number).Fault, "q");
         Bad
           (A.Expected_Cls_Limit (0.0, Ops.Not_A_Number, Ops.Not_A_Number)
              .Fault,
            "sigma");
         Bad (A.Expected_Cls_Limit (1.0, 1.0, Ops.Not_A_Number).Fault, "cl");
         Bad (A.Expected_Cls_Limit (1.0, 0.5, Ops.Infinity).Fault, "n_sigma");
         Bad (A.P_Value_Q_Tilde (Real'Last, Real'Model_Small).Fault);
         Bad (A.Cls_From_Q (Real'Last, 0.0).Fault);
         Bad (A.Expected_Cls_Limit (1.0, 0.5, -100.0).Fault);
         Bad
           (A.Expected_Cls_Limit (Real'Last, Real (Long_Float'(0.95)), 0.0)
              .Fault);
      end Error_Properties;
      procedure Check_Normal_Asymptotic is
      begin
         Check_Rows ("normal_sf", (if Real'Digits > 6 then 20 else 16), 1);
         Check_Rows ("normal_cdf", (if Real'Digits > 6 then 13 else 11), 1);
         Check_Rows ("z_from_p", 23, (if Real'Digits > 6 then 7 else 10));
         Check_Rows
           ("p_value_from_q", (if Real'Digits > 6 then 23 else 21), 3);
         Check_Rows
           ("p_value_q_tilde", (if Real'Digits > 6 then 23 else 19), 3);
         Check_Rows ("cls_from_q", 12, 3);
         Check_Rows ("expected_cls_limit", 12, 3);
         Error_Properties;
         Normal_Properties;
         Asymptotic_Properties;
      end Check_Normal_Asymptotic;
   end Type_Tests;
   package Float_Tests is new
     Type_Tests (Float, Interfaces.Unsigned_32, "cases_f32.tsv");
   package Long_Tests is new
     Type_Tests (Long_Float, Interfaces.Unsigned_64, "cases.tsv");
   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Float_Tests.Check;
      Long_Tests.Check;
   end Test_Replay;
   procedure Test_Normal_Asymptotic
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
   begin
      Float_Tests.Check_Normal_Asymptotic;
      Long_Tests.Check_Normal_Asymptotic;
   end Test_Normal_Asymptotic;
   package Long_API is new Ricemath_Phys_Stats.Asimov (Long_Float);
   use Long_API;
   type Reals is array (Positive range <>) of Long_Float;
   procedure Test_Properties (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Signals       : constant Reals := [1.0E-8, 1.0E-4, 0.1, 1.0, 10.0];
      Uncertainties : constant Reals := [0.1, 1.0, 3.0, 10.0];
      Rising        : constant Reals := [0.5, 1.0, 2.0, 4.0];
      Prev_Unc      : Long_Float := Long_Float'Last;
      Prev_Signal   : Long_Float := 0.0;
      Tiny          : constant Long_Float := 1.0E-12;
      Want          : constant Long_Float := Tiny * (1.0 - Tiny / 6.0);
      R             : constant Result := Asimov_Discovery_Z (Tiny, 1.0);
   begin
      for S of Signals loop
         declare
            D : constant Result := Asimov_Discovery_Z (S, 100.0);
            E : constant Result := Asimov_Exclusion_Z (S, 100.0);
         begin
            Assert (D.Success and then E.Success, "known background");
            Assert (D.Value > E.Value and then E.Value > 0.0, "Z0 > Z1 > 0");
            if S <= 1.0E-8 then
               Assert
                 (abs (D.Value - S / 10.0) <= 1.0E-6 * S / 10.0,
                  "discovery leading term");
               Assert
                 (abs (E.Value - S / 10.0) <= 1.0E-6 * S / 10.0,
                  "exclusion leading term");
            end if;
         end;
      end loop;
      for I in Rising'Range loop
         declare
            U : constant Result :=
              Asimov_Discovery_Z_Unc (5.0, 10.0, Uncertainties (I));
            S : constant Result := Asimov_Discovery_Z (Rising (I), 3.0);
         begin
            Assert
              (U.Success and then U.Value < Prev_Unc, "uncertainty lowers Z");
            Assert
              (S.Success and then S.Value > Prev_Signal, "signal raises Z");
            Prev_Unc := U.Value;
            Prev_Signal := S.Value;
         end;
      end loop;
      Assert
        (R.Success
         and then abs (R.Value - Want)
                  <= 4.0 * Long_Float'Model_Epsilon * Want,
         "tiny signal digits");
   end Test_Properties;
   overriding
   procedure Register_Tests (T : in out Asimov_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine
        (T, Test_Normal_Asymptotic'Access, "Normal/asymptotic Rust tests");
      Register_Routine (T, Test_Replay'Access, "f64/f32 replay and errors");
      Register_Routine (T, Test_Properties'Access, "Rust Asimov properties");
   end Register_Tests;
   overriding
   function Name (T : Asimov_Case) return AUnit.Message_String
   is (AUnit.Format ("Asimov"));
end Asimov_Tests;
