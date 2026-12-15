with Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with AUnit.Assertions;      use AUnit.Assertions;
with Fixture_Reader;
with Fixture_Replay;
with Ricemath_Phys_Stats.Lee;
with Ricemath_Phys_Stats.Onoff;
with Ricemath_Phys_Stats.Float_Ops;
--  SPARK_Mode is Off: tests exercise IEEE arithmetic.

package body Lee_Onoff_Tests
  with SPARK_Mode => Off
is
   generic
      type Real is digits <>;
      File_Name : String;
   procedure Check;
   procedure Check is
      package L is new Ricemath_Phys_Stats.Lee (Real);
      package O is new Ricemath_Phys_Stats.Onoff (Real);
      package Ops is new Ricemath_Phys_Stats.Float_Ops (Real);
      Data                      :
        constant Fixture_Replay.Case_Vectors.Vector :=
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
      end Eval;
      function Replay is new
        Fixture_Replay.Replay (Long_Float (Real'Model_Epsilon), Eval);
      procedure Rows (F : String; Count, Errors : Natural) is
         R : constant Fixture_Replay.Report := Replay (Data, F);
         E : Natural := 0;
      begin
         for C of Data loop
            if To_String (C.Function_Name) = F and then C.Error /= "-" then
               E := E + 1;
            end if;
         end loop;
         Assert (R.Rows = Count and then E = Errors, F & " coverage");
         Assert (R.Failures = 0, F & To_String (R.Message));
      end Rows;
      type Natural_Array is array (Positive range <>) of Natural;
      type Reals is array (Positive range <>) of Real;
      Tol                       : constant Real :=
        (if Real'Digits > 6 then 1.0E-12 else 32.0 * Real'Model_Epsilon);
      Last, V, Z, Q, D, B, A, C : Real;
      procedure Near (X, Y, Scale : Real) is
      begin
         Assert (abs (X - Y) <= Tol * Scale, "numeric property");
      end Near;
   begin
      --  Given both fixture tables, when replayed, then O/X and errors match.
      Rows ("gross_vitells_p_global", (if Real'Digits > 6 then 10 else 9), 2);
      Rows ("trials_factor", 8, 2);
      Rows ("sidak_p_global", 13, 4);
      Rows ("li_ma_z", 15, 2);
      Rows ("onoff_profile_b", 11, 2);
      Rows ("onoff_q", 10, 1);
      --  Given search levels, when up-crossings vanish, then the local tail remains.
      for X of Reals'(0.0, 1.0, 4.0, 9.0, 25.0) loop
         V := L.Gaussian.Normal_Sf (Ops.Sqrt (X)).Value;
         Assert
           (L.Gross_Vitells_P_Global (X, 3.0, 1.0).Value >= V, "global bound");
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
         V);
      --  Given on/off counts, when s=0, then Li-Ma is the signed root of q.
      for Alpha of Reals'(0.25, 0.4, 1.0, 0.1, 0.2, 0.5) loop
         for On_Count of Natural_Array'(15, 100, 50, 3, 0, 10) loop
            Z := O.Li_Ma_Z (On_Count, 40, Alpha).Value;
            D := Real (On_Count) - Alpha * 40.0;
            Q := Ops.Sqrt (O.Onoff_Q (On_Count, 40, 1.0 / Alpha, 0.0).Value);
            Near (Z, (if D < 0.0 then -Q else Q), Real'Max (abs Z, Q));
            Assert
              ((if D = 0.0 then Z = 0.0 else Z * D > 0.0), "signed excess");
         end loop;
      end loop;
      Near (O.Onoff_Q (40, 100, 4.0, 15.0).Value, 0.0, 1.0);
      --  Given an interior profile, when used in the score, then it vanishes.
      for S of Reals'(3.0, 2.0, 1.0E8) loop
         B := O.Onoff_Profile_B (100, 1000, 10.0, S).Value;
         Assert (Ops.Is_Finite (B) and then B > 0.0, "positive stable root");
         A := 100.0 / (S + B);
         C := 1000.0 / B;
         Near (A - 1.0 + C - 10.0, 0.0, abs A + 1.0 + abs C + 10.0);
      end loop;
   end Check;
   procedure Check_Float is new Check (Float, "cases_f32.tsv");
   procedure Check_Long is new Check (Long_Float, "cases.tsv");
   procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Check_Float;
      Check_Long;
   end Run;
   procedure Register_Tests (T : in out Test_Case) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Run'Access, "Lee/onoff replay and properties");
   end Register_Tests;
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Lee/onoff");
   end Name;
end Lee_Onoff_Tests;
