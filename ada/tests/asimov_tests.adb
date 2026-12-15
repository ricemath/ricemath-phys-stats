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
with Ricemath_Phys_Stats.Lee;
with Ricemath_Phys_Stats.Onoff;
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
   end Type_Tests;
   package body Type_Tests is
      package API is new Ricemath_Phys_Stats.Asimov (Real);
      package Ops is new Ricemath_Phys_Stats.Float_Ops (Real);
      use API;
      package L is new Ricemath_Phys_Stats.Lee (Real);
      package O is new Ricemath_Phys_Stats.Onoff (Real);
      package A is new Ricemath_Phys_Stats.Asymptotic (Real);
      package N renames A.Gaussian;
      function Sf (Z : Real) return N.Result renames N.Normal_Sf;
      function Cdf (Z : Real) return N.Result renames N.Normal_Cdf;
      function Zp (P : Real) return N.Result renames N.Z_From_P;
      use type A.Pair_Result;
      function Limit (S, C, B : Real) return N.Result
      renames A.Expected_Cls_Limit;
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
      function Eval_Lee_Onoff
        (C : Fixture_Replay.Fixture_Case) return Fixture_Replay.Outcome
      is
         F : constant String := To_String (C.Function_Name);
         R : O.Result;
         V : L.Result;
      begin
         if F = "li_ma_z" then
            R :=
              O.Li_Ma_Z
                (Natural (Arg (C, 1)), Natural (Arg (C, 2)), Arg (C, 3));
         elsif F = "onoff_profile_b" then
            R :=
              O.Onoff_Profile_B
                (Natural (Arg (C, 1)),
                 Natural (Arg (C, 2)),
                 Arg (C, 3),
                 Arg (C, 4));
         elsif F = "onoff_q" then
            R :=
              O.Onoff_Q
                (Natural (Arg (C, 1)),
                 Natural (Arg (C, 2)),
                 Arg (C, 3),
                 Arg (C, 4));
         else
            V :=
              (if F = "sidak_p_global"
               then L.Sidak_P_Global (Arg (C, 1), Arg (C, 2))
               elsif F = "trials_factor"
               then L.Trials_Factor (Arg (C, 1), Arg (C, 2), Arg (C, 3))
               else
                 L.Gross_Vitells_P_Global
                   (Arg (C, 1), Arg (C, 2), Arg (C, 3)));
            R := (if V.Success then (True, V.Value) else (False, V.Fault));
         end if;
         return
           (if R.Success
            then
              (Count  => 1,
               Values => [1 => Long_Float (R.Value), others => 0.0],
               others => <>)
            else (Failed => True, Error => R.Fault, others => <>));
      end Eval_Lee_Onoff;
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
         if F = "li_ma_z"
           or else F = "onoff_profile_b"
           or else F = "onoff_q"
           or else F = "gross_vitells_p_global"
           or else F = "trials_factor"
           or else F = "sidak_p_global"
         then
            return Eval_Lee_Onoff (C);
         elsif F = "p_value_from_q" or else F = "p_value_q_tilde" then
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
            return Scalar (Sf (Arg (C, 1)));
         elsif F = "normal_cdf" then
            return Scalar (Cdf (Arg (C, 1)));
         elsif F = "z_from_p" then
            return Scalar (Zp (Arg (C, 1)));
         elsif F = "cls_from_q" then
            return Scalar (A.Cls_From_Q (Arg (C, 1), Arg (C, 2)));
         elsif F = "expected_cls_limit" then
            return Scalar (Limit (Arg (C, 1), Arg (C, 2), Arg (C, 3)));
         elsif F = "asimov_discovery_z" then
            R := Asimov_Discovery_Z (Arg (C, 1), Arg (C, 2));
         elsif F = "asimov_exclusion_z" then
            R := Asimov_Exclusion_Z (Arg (C, 1), Arg (C, 2));
         else
            R := Asimov_Discovery_Z_Unc (Arg (C, 1), Arg (C, 2), Arg (C, 3));
         end if;
         return
           Scalar ((if R.Success then (True, R.Value) else (False, R.Fault)));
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
      procedure Check_Asimov is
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
      end Check_Asimov;
      Eps     : constant Real := Real'Model_Epsilon;
      Tol     : constant Real :=
        (if Real'Digits > 6 then 1.0E-14 else 32.0 * Eps);
      Cl      : constant Real := Real (Long_Float'(0.95));
      NaN     : constant Real := Ops.Not_A_Number;
      procedure Near (X, Y : Real; Bound : Real := 0.0) is
      begin
         Assert (abs (X - Y) <= Bound, "numeric property");
      end Near;
      function R64 (X : Long_Float) return Real
      is (Real (X));
      procedure Normal_Properties is
         Last, P : Real := 1.0;
      begin
         for Z of Reals'(0.0, 0.1, 0.5, 1.0, 1.96, 3.0, 6.0) loop
            Near (Sf (Z).Value + Sf (-Z).Value, 1.0, 2.0 * Eps);
            Near (Cdf (Z).Value, Sf (-Z).Value);
         end loop;
         for Z of Reals'(0.25, 1.0, 2.5, 5.0, 8.0, 20.0, 37.0) loop
            if Real'Digits > 6 or else Z <= 8.0 then
               Near (Zp (Sf (Z).Value).Value, Z, Tol * Z);
            end if;
         end loop;
         Near (Zp (R64 (1.0E-30)).Value, R64 (11.464024), 1.0E-4);
         for P of Reals'(0.6, 0.75, 0.9, 0.999) loop
            Near (Zp (P).Value, -Zp (1.0 - P).Value);
         end loop;
         for K in 0 .. (if Real'Digits > 6 then 75 else 24) loop
            P := Sf (Real (K) * 0.5).Value;
            Assert (P > 0.0 and then P < Last, "monotone tail");
            Last := P;
         end loop;
      end Normal_Properties;
      procedure Asymptotic_Properties is
         Last, V               : Real := 1.0;
         R, At_Boundary, Above : A.Pair_Result;
      begin
         Near (A.P_Value_From_Q (25.0).Z, 5.0);
         Near (A.P_Value_From_Q (25.0).P, Sf (5.0).Value);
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
            Near (R.Z, (3.0 * (M * M)) / (2.0 * M));
            Near (R.P, Sf (R.Z).Value);
         end loop;
         Last := 2.0;
         for Qa of Reals'(0.0, 1.0, 4.0, 9.0, 25.0) loop
            V := A.Cls_From_Q (4.0, Qa).Value;
            Assert (V > 0.0 and then V <= 1.0 and then V < Last, "CLs order");
            Last := V;
         end loop;
         Last := 0.0;
         for Band in -2 .. 2 loop
            V := Limit (1.0, Cl, Real (Band)).Value;
            Assert (V > Last, "ordered bands");
            Near (Limit (2.0, Cl, Real (Band)).Value, 2.0 * V);
            Last := V;
         end loop;
         Near (Limit (1.0, Cl, 0.0).Value, Zp (R64 (0.025)).Value, 4.0 * Eps);
      end Asymptotic_Properties;
      procedure Bad (Fault : Error; Name : String := "") is
      begin
         Assert
           (Fault.Kind = (if Name = "" then No_Value else Invalid_Input),
            "error kind");
         Assert (Name = "" or else Image (Fault.Name) = Name, "input order");
      end Bad;
      procedure Lee_Onoff_Errors is
      begin
         Bad (L.Gross_Vitells_P_Global (-1.0, -1.0, -1.0).Fault, "q");
         Bad (L.Trials_Factor (0.0, -1.0, -1.0).Fault, "n_ref");
         Bad (L.Trials_Factor (0.0, 0.0, NaN).Fault, "q_ref");
         Bad (L.Trials_Factor (Real'Last, 0.0, 0.0).Fault);
         Bad (L.Gross_Vitells_P_Global (0.0, 0.0, Real'Last).Fault);
         Bad (O.Li_Ma_Z (Max_Count + 1, Max_Count + 1, NaN).Fault, "n_on");
         Bad (O.Onoff_Profile_B (0, Max_Count + 1, NaN, -1.0).Fault, "n_off");
         Bad (O.Onoff_Q (0, 0, NaN, -1.0).Fault, "tau");
         Bad (O.Onoff_Q (0, 0, 1.0, NaN).Fault, "s");
         Bad (O.Li_Ma_Z (1, 1, Real'Last).Fault);
      end Lee_Onoff_Errors;
      procedure Check_Lee_Onoff is
         type Sample is record
            On_Count, Off_Count : Natural;
            Alpha               : Real;
         end record;
         type Samples is array (Positive range <>) of Sample;
         Last, V, Z, Q, D, B, A, C : Real;
      begin
         --  Given both fixture tables, when replayed, then O/X and errors match.
         Check_Rows
           ("gross_vitells_p_global", (if Real'Digits > 6 then 10 else 9), 2);
         Check_Rows ("trials_factor", 8, 2);
         Check_Rows ("sidak_p_global", 13, 4);
         Check_Rows ("li_ma_z", 15, 2);
         Check_Rows ("onoff_profile_b", 11, 2);
         Check_Rows ("onoff_q", 10, 1);
         --  Given search levels, when up-crossings vanish, then the local tail remains.
         for X of Reals'(0.0, 1.0, 4.0, 9.0, 25.0) loop
            V := L.Gaussian.Normal_Sf (Ops.Sqrt (X)).Value;
            Assert
              (L.Gross_Vitells_P_Global (X, 3.0, 1.0).Value >= V,
               "global bound");
            Near (L.Gross_Vitells_P_Global (X, 0.0, 1.0).Value, V, 0.0);
         end loop;
         Last := 1.0;
         Near (L.Trials_Factor (9.0, 0.0, 1.0).Value, 1.0, 0.0);
         for X of Reals'(1.0, 2.0, 5.0, 10.0) loop
            V := L.Trials_Factor (9.0, X, 1.0).Value;
            Assert (V > Last, "trials factor rises");
            Last := V;
         end loop;
         Last := 0.0;
         for X of Reals'(1.0, 2.0, 10.0, 100.0) loop
            V := L.Sidak_P_Global (0.01, X).Value;
            Assert (V > Last, "Sidak rises");
            Last := V;
         end loop;
         Near (L.Sidak_P_Global (0.0, 5.0).Value, 0.0, 0.0);
         Near (L.Sidak_P_Global (1.0, 5.0).Value, 1.0, 0.0);
         V := Real (Long_Float'(1.0E-12));
         Near
           (L.Sidak_P_Global (V, 100.0).Value,
            100.0 * V * (1.0 - 99.0 * V / 2.0),
            (if Real'Digits > 6 then 1.0E-14 else 32.0 * Eps) * 100.0 * V);
         --  Given on/off counts, when s=0, then Li-Ma is the signed root of q.
         for P of
           Samples'
             ((15, 40, 0.25),
              (100, 200, 0.4),
              (50, 10, 1.0),
              (3, 100, 0.1),
              (0, 10, 0.2),
              (10, 0, 0.2),
              (10, 20, 0.5),
              (0, 0, 0.5))
         loop
            Z := O.Li_Ma_Z (P.On_Count, P.Off_Count, P.Alpha).Value;
            D := Real (P.On_Count) - P.Alpha * Real (P.Off_Count);
            Q :=
              Ops.Sqrt
                (O.Onoff_Q (P.On_Count, P.Off_Count, 1.0 / P.Alpha, 0.0)
                   .Value);
            Near
              (Z,
               (if D < 0.0 then -Q else Q),
               (if Real'Digits > 6 then 1.0E-12 else 32.0 * Eps)
               * Real'Max (abs Z, Q));
            Assert
              ((if D = 0.0 then Z = 0.0 else Z * D > 0.0), "signed excess");
         end loop;
         Near (O.Onoff_Q (40, 100, 4.0, 15.0).Value, 0.0, 1.0E-12);
         --  Given an interior profile, when used in the score, then it vanishes.
         for P of Samples'((10, 20, 2.0), (0, 5, 1.0), (100, 1000, 10.0)) loop
            V :=
              (if P.On_Count = 10
               then 3.0
               elsif P.On_Count = 0
               then 2.0
               else 1.0E8);
            B := O.Onoff_Profile_B (P.On_Count, P.Off_Count, P.Alpha, V).Value;
            Assert
              (Ops.Is_Finite (B) and then B > 0.0, "positive stable root");
            A := Real (P.On_Count) / (V + B);
            C := Real (P.Off_Count) / B;
            Near
              (A - 1.0 + C - P.Alpha,
               0.0,
               (if Real'Digits > 6 then 1.0E-12 else 32.0 * Eps)
               * (abs A + 1.0 + abs C + P.Alpha));
         end loop;
      end Check_Lee_Onoff;
      procedure Check is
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
         Check_Asimov;
         Check_Lee_Onoff;
         Lee_Onoff_Errors;
         Bad (A.P_Value_Q_Tilde (-1.0, 0.0).Fault, "q");
         Bad (A.Cls_From_Q (-1.0, NaN).Fault, "q");
         Bad (Limit (0.0, NaN, NaN).Fault, "sigma");
         Bad (Limit (1.0, 1.0, NaN).Fault, "cl");
         Bad (Limit (1.0, 0.5, Ops.Infinity).Fault, "n_sigma");
         Bad (A.P_Value_Q_Tilde (Real'Last, Real'Model_Small).Fault);
         Bad (A.Cls_From_Q (Real'Last, 0.0).Fault);
         Bad (Limit (1.0, 0.5, -100.0).Fault);
         Bad (Limit (Real'Last, Cl, 0.0).Fault);
         Normal_Properties;
         Asymptotic_Properties;
      end Check;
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
      Register_Routine (T, Test_Replay'Access, "f64/f32 replay and errors");
      Register_Routine (T, Test_Properties'Access, "Rust Asimov properties");
   end Register_Tests;
   overriding
   function Name (T : Asimov_Case) return AUnit.Message_String
   is (AUnit.Format ("Asimov"));
end Asimov_Tests;
