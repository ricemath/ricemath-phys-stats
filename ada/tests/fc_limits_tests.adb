with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with AUnit.Assertions;
with Fixture_Reader;
with Fixture_Replay;
with Ricemath_Phys_Stats;
with Ricemath_Phys_Stats.Float_Ops;
with Ricemath_Phys_Stats.Fc_Poisson;
with Ricemath_Phys_Stats.Limits;
--  SPARK_Mode is Off: tests compare IEEE float values.

package body Fc_Limits_Tests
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
      package F is new Ricemath_Phys_Stats.Fc_Poisson (Real);
      package L is new Ricemath_Phys_Stats.Limits (Real);
      package Ops is new Ricemath_Phys_Stats.Float_Ops (Real);
      Data : constant Fixture_Replay.Case_Vectors.Vector :=
        Fixture_Replay.Cases (Fixture_Reader.Fixture_Dir & "/" & File_Name);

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

      function Two (A, B : Long_Float) return Fixture_Replay.Outcome
      is (Count => 2, Values => [A, B, others => 0.0], others => <>);

      function Eval
        (C : Fixture_Replay.Fixture_Case) return Fixture_Replay.Outcome
      is
         Name : constant String := To_String (C.Function_Name);
      begin
         if Name = "fc_acceptance" then
            declare
               R : constant F.Acceptance_Result :=
                 F.Fc_Acceptance (Arg (C, 1), Arg (C, 2), Arg (C, 3));
            begin
               return
                 (if R.Success
                  then Two (Long_Float (R.Value (1)), Long_Float (R.Value (2)))
                  else Fault (R.Fault));
            end;
         elsif Name = "fc_interval" then
            declare
               R : constant F.Interval_Result :=
                 F.Fc_Interval
                   (Natural (Arg (C, 1)),
                    Arg (C, 2),
                    Arg (C, 3),
                    Arg (C, 4),
                    Arg (C, 5));
            begin
               return
                 (if R.Success
                  then Two (Long_Float (R.Value (1)), Long_Float (R.Value (2)))
                  else Fault (R.Fault));
            end;
         elsif Name = "central_interval" then
            declare
               R : constant L.Pair_Result :=
                 L.Central_Interval (Natural (Arg (C, 1)), Arg (C, 2));
            begin
               return
                 (if R.Success
                  then Two (Long_Float (R.Value (1)), Long_Float (R.Value (2)))
                  else Fault (R.Fault));
            end;
         end if;
         declare
            R : constant L.Result :=
              (if Name = "upper_limit"
               then L.Upper_Limit (Natural (Arg (C, 1)), Arg (C, 2))
               else L.Lower_Limit (Natural (Arg (C, 1)), Arg (C, 2)));
         begin
            return (if R.Success then One (R.Value) else Fault (R.Fault));
         end;
      end Eval;

      function Replay is new
        Fixture_Replay.Replay (Long_Float (Real'Model_Epsilon), Eval);

      procedure Check_Rows (Name : String) is
         R : constant Fixture_Replay.Report := Replay (Data, Name);
      begin
         Assert (R.Failures = 0, Name & " " & To_String (R.Message));
      end Check_Rows;

      --  Port of the Rust test limits_solve_their_equations.
      procedure Check_Equations is
         Ns : constant array (1 .. 6) of Natural := [0, 1, 2, 5, 10, 100];
      begin
         for N of Ns loop
            declare
               Up : constant L.Result := L.Upper_Limit (N, 0.95);
            begin
               Assert (Up.Success, "upper limit succeeds");
               Assert
                 (abs (Long_Float (L.P.Cdf (L.P.Wide_Count (N), Up.Value)) - 0.05)
                  <= 1.0E3 * Long_Float (Real'Model_Epsilon),
                  "cdf at the upper limit");
               if N > 0 then
                  declare
                     Lo : constant L.Result := L.Lower_Limit (N, 0.95);
                     Ci : constant L.Pair_Result :=
                       L.Central_Interval (N, 0.9);
                  begin
                     Assert (Lo.Success and then Ci.Success, "lower, central");
                     Assert
                       (abs (Long_Float (L.P.Sf (L.P.Wide_Count (N), Lo.Value))
                             - 0.05)
                        <= 1.0E3 * Long_Float (Real'Model_Epsilon),
                        "sf at the lower limit");
                  end;
               end if;
            end;
         end loop;
      end Check_Equations;

      --  Port of the Rust test input_rules.
      procedure Check_Inputs is
         A : constant L.Result := L.Upper_Limit (1_000_001, 0.9);
         Nan : constant Real := Ops.Not_A_Number;
         Bads : constant array (1 .. 3) of Real := [0.0, 1.0, Nan];
      begin
         Assert
           (not A.Success
            and then A.Fault.Kind = Invalid_Input
            and then Image (A.Fault.Name) = "n",
            "n above Max_Count");
         for Bad of Bads loop
            declare
               R : constant L.Result := L.Lower_Limit (3, Bad);
            begin
               Assert
                 (not R.Success and then Image (R.Fault.Name) = "cl",
                  "cl out of range");
            end;
         end loop;
      end Check_Inputs;

      procedure Check is
      begin
         Check_Rows ("fc_acceptance");
         Check_Rows ("fc_interval");
         Check_Rows ("upper_limit");
         Check_Rows ("lower_limit");
         Check_Rows ("central_interval");
         Check_Equations;
         Check_Inputs;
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
   procedure Register_Tests (T : in out Fc_Limits_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine
        (T, Test_Replay'Access, "f64/f32 fc_poisson and limits replay");
   end Register_Tests;

   overriding
   function Name (T : Fc_Limits_Case) return AUnit.Message_String
   is (AUnit.Format ("Fc_poisson and limits"));
end Fc_Limits_Tests;
