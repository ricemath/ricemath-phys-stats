with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with AUnit.Assertions;
with Fixture_Reader;
with Fixture_Replay;
with Ricemath_Phys_Stats;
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
      package L is new Ricemath_Phys_Stats.Limits (Real);
      package F renames L.F;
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

      function Out_Of
        (Ok : Boolean; E : Error; Cnt : Natural; A, B : Long_Float)
         return Fixture_Replay.Outcome
      is (if Ok
          then (Count => Cnt, Values => [A, B, others => 0.0], others => <>)
          else (Failed => True, Error => E, others => <>));

      function Eval
        (C : Fixture_Replay.Fixture_Case) return Fixture_Replay.Outcome
      is
         Name : constant String := To_String (C.Function_Name);
         Acc  : constant Boolean := Name = "fc_acceptance";
         N    : constant Natural := (if Acc then 0 else Natural (Arg (C, 1)));
         A    : constant F.Acceptance_Result :=
           (if Acc
            then F.Fc_Acceptance (Arg (C, 1), Arg (C, 2), Arg (C, 3))
            else (Success => False, Fault => <>));
         I    : constant F.Interval_Result :=
           (if Name = "fc_interval"
            then
              F.Fc_Interval (N, Arg (C, 2), Arg (C, 3), Arg (C, 4), Arg (C, 5))
            elsif Name = "central_interval"
            then L.Central_Interval (N, Arg (C, 2))
            else (Success => False, Fault => <>));
         R    : constant L.Result :=
           (if Name = "upper_limit"
            then L.Upper_Limit (N, Arg (C, 2))
            elsif Name = "lower_limit"
            then L.Lower_Limit (N, Arg (C, 2))
            else (Success => False, Fault => <>));
      begin
         if Acc then
            if not A.Success then
               return (Failed => True, Error => A.Fault, others => <>);
            end if;
            return
              Out_Of
                (True,
                 Error'(others => <>),
                 2,
                 Long_Float (A.Value (1)),
                 Long_Float (A.Value (2)));
         elsif Name in "fc_interval" | "central_interval" then
            if not I.Success then
               return (Failed => True, Error => I.Fault, others => <>);
            end if;
            return
              Out_Of
                (True,
                 Error'(others => <>),
                 2,
                 Long_Float (I.Value (1)),
                 Long_Float (I.Value (2)));
         end if;
         if not R.Success then
            return (Failed => True, Error => R.Fault, others => <>);
         end if;
         return
           Out_Of (True, Error'(others => <>), 1, Long_Float (R.Value), 0.0);
      end Eval;

      function Replay is new
        Fixture_Replay.Replay (Long_Float (Real'Model_Epsilon), Eval);

      procedure Check_Rows (Name : String) is
         R : constant Fixture_Replay.Report := Replay (Data, Name);
      begin
         Assert (R.Failures = 0, Name & " " & To_String (R.Message));
      end Check_Rows;

      --  Port of the Rust test limits_solve_their_equations.
      type Nat_Array is array (Positive range <>) of Natural;
      type Real_Array is array (Positive range <>) of Real;

      procedure Check_Equations is
         Tol : constant Long_Float := 1.0E3 * Long_Float (Real'Model_Epsilon);
      begin
         for N of Nat_Array'[0, 1, 2, 5, 10, 100] loop
            declare
               W  : constant L.P.Wide_Count := L.P.Wide_Count (N);
               Up : constant L.Result := L.Upper_Limit (N, 0.95);
               Lo : constant L.Result := L.Lower_Limit (N, 0.95);
            begin
               Assert (Up.Success and then Lo.Success, "limits succeed");
               Assert
                 (abs (Long_Float (L.P.Cdf (W, Up.Value)) - 0.05) <= Tol,
                  "cdf at the upper limit");
               Assert
                 (N = 0
                  or else abs (Long_Float (L.P.Sf (W, Lo.Value)) - 0.05)
                          <= Tol,
                  "sf at the lower limit");
            end;
         end loop;
      end Check_Equations;

      --  Port of the Rust test input_rules.
      procedure Check_Inputs is
      begin
         Assert (Image (L.Upper_Limit (1_000_001, 0.9).Fault.Name) = "n", "n");
         for Bad of Real_Array'[0.0, 1.0, 2.0] loop
            Assert (Image (L.Lower_Limit (3, Bad).Fault.Name) = "cl", "cl");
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
