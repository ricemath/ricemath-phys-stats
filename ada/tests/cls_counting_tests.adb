with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with AUnit.Assertions;
with Fixture_Reader;
with Fixture_Replay;
with Ricemath_Phys_Stats;
with Ricemath_Phys_Stats.Cls;
with Ricemath_Phys_Stats.Counting;
--  SPARK_Mode is Off: tests compare IEEE float values.

package body Cls_Counting_Tests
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
      package K is new Ricemath_Phys_Stats.Cls (Real);
      package N is new Ricemath_Phys_Stats.Counting (Real);
      Data : constant Fixture_Replay.Case_Vectors.Vector :=
        Fixture_Replay.Cases (Fixture_Reader.Fixture_Dir & "/" & File_Name);

      --  The I-th comma-separated argument of the row.
      function Arg (C : Fixture_Replay.Fixture_Case; I : Positive) return Long_Float
      is
         S     : constant String := To_String (C.Args);
         First : Positive := S'First;
         Stop  : Natural;
      begin
         for J in 2 .. I loop
            First := Ada.Strings.Fixed.Index (S, ",", First) + 1;
         end loop;
         Stop := Ada.Strings.Fixed.Index (S, ",", First);
         return
           Fixture_Reader.Parse_Float
             (S (First .. (if Stop = 0 then S'Last else Stop - 1)));
      end Arg;

      function Count (C : Fixture_Replay.Fixture_Case; I : Positive) return Natural
      is (Natural (Arg (C, I)));

      function Real_Arg (C : Fixture_Replay.Fixture_Case; I : Positive) return Real
      is (Real (Arg (C, I)));

      function Fault (E : Error) return Fixture_Replay.Outcome
      is (Failed => True, Error => E, others => <>);

      function Eval
        (C : Fixture_Replay.Fixture_Case) return Fixture_Replay.Outcome
      is
         F : constant String := To_String (C.Function_Name);
      begin
         if F = "cls_values" then
            declare
               R : constant K.Triple_Result :=
                 K.Cls_Values (Count (C, 1), Real_Arg (C, 2), Real_Arg (C, 3));
            begin
               if not R.Success then
                  return Fault (R.Fault);
               end if;
               return
                 (Count  => 3,
                  Values =>
                    [Long_Float (R.Value (1)),
                     Long_Float (R.Value (2)),
                     Long_Float (R.Value (3)),
                     others => 0.0],
                  others => <>);
            end;
         elsif F = "cls_upper_limit" then
            declare
               R : constant K.Result :=
                 K.Cls_Upper_Limit
                   (Count (C, 1), Real_Arg (C, 2), Real_Arg (C, 3));
            begin
               return
                 (if R.Success
                  then
                    (Count => 1,
                     Values => [1 => Long_Float (R.Value), others => 0.0],
                     others => <>)
                  else Fault (R.Fault));
            end;
         elsif F = "cls_expected_limits" then
            declare
               R : constant K.Quintuple_Result :=
                 K.Cls_Expected_Limits (Real_Arg (C, 1), Real_Arg (C, 2));
               O : Fixture_Replay.Outcome := (Count => 5, others => <>);
            begin
               if not R.Success then
                  return Fault (R.Fault);
               end if;
               for I in 1 .. 5 loop
                  O.Values (I) := Long_Float (R.Value (I));
               end loop;
               return O;
            end;
         elsif F = "discovery_p_value" then
            declare
               R : constant N.Pair_Result :=
                 N.Discovery_P_Value (Count (C, 1), Real_Arg (C, 2));
            begin
               return
                 (if R.Success
                  then
                    (Count  => 2,
                     Values =>
                       [Long_Float (R.Value (1)),
                        Long_Float (R.Value (2)),
                        others => 0.0],
                     others => <>)
                  else Fault (R.Fault));
            end;
         elsif F = "lr_discovery_z" then
            declare
               R : constant N.Result :=
                 N.Lr_Discovery_Z (Count (C, 1), Real_Arg (C, 2));
            begin
               return
                 (if R.Success
                  then
                    (Count => 1,
                     Values => [1 => Long_Float (R.Value), others => 0.0],
                     others => <>)
                  else Fault (R.Fault));
            end;
         else
            declare
               R : constant N.Count_Result :=
                 N.Discovery_Count (Real_Arg (C, 1), Real_Arg (C, 2));
            begin
               return
                 (if R.Success
                  then
                    (Count => 1,
                     Values => [1 => Long_Float (R.Value), others => 0.0],
                     others => <>)
                  else Fault (R.Fault));
            end;
         end if;
      end Eval;

      function Replay is new
        Fixture_Replay.Replay (Long_Float (Real'Model_Epsilon), Eval);

      procedure Check_Rows (F : String) is
         R : constant Fixture_Replay.Report := Replay (Data, F);
      begin
         Assert (R.Failures = 0, F & " " & To_String (R.Message));
      end Check_Rows;

      procedure Check is
         Z : constant K.Triple_Result := K.Cls_Values (0, 0.0, 0.0);
         U : constant K.Result := K.Cls_Upper_Limit (0, 2.0, 0.5);
         L : constant N.Result := N.Lr_Discovery_Z (0, 2.0);
      begin
         Check_Rows ("cls_values");
         Check_Rows ("cls_upper_limit");
         Check_Rows ("cls_expected_limits");
         Check_Rows ("discovery_p_value");
         Check_Rows ("lr_discovery_z");
         Check_Rows ("discovery_count");
         --  Rust doc examples: zero signal gives CLs = 1; n=0 limit ln 2.
         Assert
           (Z.Success and then Z.Value (1) = 1.0
            and then Z.Value (2) = 1.0
            and then Z.Value (3) = 1.0,
            "cls_values zero");
         Assert
           (U.Success and then abs (Long_Float (U.Value) - 0.6931471805599453)
            <= (if Real'Digits > 6 then 1.0E-14 else 1.0E-6),
            "cls_upper_limit n=0");
         Assert
           (L.Success and then Long_Float (L.Value) = -2.0, "lr z for n=0");
         --  Input order of the Rust docs.
         Assert
           (Image (K.Cls_Values (Max_Count + 1, -1.0, 0.0).Fault.Name) = "n",
            "n first");
         Assert
           (Image (K.Cls_Upper_Limit (1, 1.0, 1.0).Fault.Name) = "cl",
            "cl last");
         Assert
           (Image (K.Cls_Expected_Limits (0.0, 0.5).Fault.Name) = "b",
            "b above 0");
         Assert
           (Image (N.Discovery_P_Value (0, 1.0).Fault.Name) = "n", "n >= 1");
         Assert
           (N.Discovery_Count (1.0, 1.0).Success
            and then N.Discovery_Count (1.0, 3.0).Value = 6,
            "discovery_count b=1 z=3");
      end Check;
   end Type_Tests;

   package Float_Tests is new Type_Tests (Float, "cases_f32.tsv");
   package Long_Tests is new Type_Tests (Long_Float, "cases.tsv");

   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Float_Tests.Check;
      Long_Tests.Check;
   end Test_Replay;

   overriding
   procedure Register_Tests (T : in out Cls_Counting_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine
        (T, Test_Replay'Access, "f64/f32 replay and Rust tests");
   end Register_Tests;

   overriding
   function Name (T : Cls_Counting_Case) return AUnit.Message_String
   is (AUnit.Format ("Cls and counting"));
end Cls_Counting_Tests;
