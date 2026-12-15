with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with AUnit.Assertions;
with Fixture_Reader;
with Fixture_Replay;
with Ricemath_Phys_Stats;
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
      package N is new Ricemath_Phys_Stats.Counting (Real);
      Data : constant Fixture_Replay.Case_Vectors.Vector :=
        Fixture_Replay.Cases (Fixture_Reader.Fixture_Dir & "/" & File_Name);

      --  The I-th comma-separated argument of the row.
      function Arg (C : Fixture_Replay.Fixture_Case; I : Positive) return Real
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
           Real
             (Fixture_Reader.Parse_Float
                (S (First .. (if Stop = 0 then S'Last else Stop - 1))));
      end Arg;
      function Fault (E : Error) return Fixture_Replay.Outcome
      is (Failed => True, Error => E, others => <>);
      function One (V : Real) return Fixture_Replay.Outcome
      is (Count  => 1,
          Values => [1 => Long_Float (V), others => 0.0],
          others => <>);

      function Eval
        (C : Fixture_Replay.Fixture_Case) return Fixture_Replay.Outcome
      is
         F : constant String := To_String (C.Function_Name);
      begin
         if F = "discovery_p_value" then
            declare
               R : constant N.Pair_Result :=
                 N.Discovery_P_Value (Natural (Arg (C, 1)), Arg (C, 2));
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
                 N.Lr_Discovery_Z (Natural (Arg (C, 1)), Arg (C, 2));
            begin
               return (if R.Success then One (R.Value) else Fault (R.Fault));
            end;
         end if;
         declare
            R : constant N.Count_Result :=
              N.Discovery_Count (Arg (C, 1), Arg (C, 2));
         begin
            return
              (if R.Success then One (Real (R.Value)) else Fault (R.Fault));
         end;
      end Eval;

      function Replay is new
        Fixture_Replay.Replay (Long_Float (Real'Model_Epsilon), Eval);

      procedure Check_Rows (F : String) is
         R : constant Fixture_Replay.Report := Replay (Data, F);
      begin
         Assert (R.Failures = 0, F & " " & To_String (R.Message));
      end Check_Rows;

      procedure Check is
         L : constant N.Result := N.Lr_Discovery_Z (0, 2.0);
      begin
         Check_Rows ("discovery_p_value");
         Check_Rows ("lr_discovery_z");
         Check_Rows ("discovery_count");
         --  Rust tests: n=0 gives -sqrt(2b); input order; count for z=3.
         Assert (L.Success and then Long_Float (L.Value) = -2.0, "n=0");
         Assert (Image (N.Discovery_P_Value (0, 1.0).Fault.Name) = "n", "n");
         Assert (N.Discovery_Count (1.0, 3.0).Value = 6, "count b=1");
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
      Register_Routine (T, Test_Replay'Access, "f64/f32 counting replay");
   end Register_Tests;

   overriding
   function Name (T : Cls_Counting_Case) return AUnit.Message_String
   is (AUnit.Format ("Cls and counting"));
end Cls_Counting_Tests;
