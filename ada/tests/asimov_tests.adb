with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with Ada.Unchecked_Conversion;
with Interfaces;
with AUnit.Assertions;
with Fixture_Reader;
with Fixture_Replay;
with Ricemath_Phys_Stats;
with Ricemath_Phys_Stats.Asimov;
with Ricemath_Phys_Stats.Float_Ops;

package body Asimov_Tests is

   use AUnit.Assertions;
   use Ada.Strings.Unbounded;
   use Ricemath_Phys_Stats;

   generic
      type Real is digits <>;
      File_Name : String;
   procedure Check_Type;

   procedure Check_Type is
      package API is new Ricemath_Phys_Stats.Asimov (Real);
      package Ops is new Ricemath_Phys_Stats.Float_Ops (Real);
      use API;
      Data : constant Fixture_Replay.Case_Vectors.Vector :=
        Fixture_Replay.Cases (Fixture_Reader.Fixture_Dir & "/" & File_Name);

      function Arg (C : Fixture_Replay.Fixture_Case; N : Positive)
        return Real
      is
         S : constant String := To_String (C.Args);
         First : Positive := S'First;
         Last : Natural;
      begin
         for I in 1 .. N loop
            Last := Ada.Strings.Fixed.Index (S, ",", First);
            if Last = 0 then
               Last := S'Last + 1;
            end if;
            if I = N then
               return Real (Fixture_Reader.Parse_Float (S (First .. Last - 1)));
            end if;
            First := Last + 1;
         end loop;
         raise Program_Error;
      end Arg;

      function Eval (C : Fixture_Replay.Fixture_Case)
        return Fixture_Replay.Outcome
      is
         F : constant String := To_String (C.Function_Name);
         R : Result;
      begin
         if F = "asimov_discovery_z" then
            R := Asimov_Discovery_Z (Arg (C, 1), Arg (C, 2));
         elsif F = "asimov_exclusion_z" then
            R := Asimov_Exclusion_Z (Arg (C, 1), Arg (C, 2));
         else
            R := Asimov_Discovery_Z_Unc
              (Arg (C, 1), Arg (C, 2), Arg (C, 3));
         end if;
         if R.Success then
            return (Failed => False, Count => 1,
                    Values => [1 => Long_Float (R.Value), others => 0.0],
                    others => <>);
         end if;
         return (Failed => True, Error => R.Fault, others => <>);
      end Eval;

      function Replay is new Fixture_Replay.Replay
        (Long_Float (Real'Model_Epsilon), Eval);

      procedure Check_Rows (F : String; Rows, Errors : Natural) is
         R : constant Fixture_Replay.Report := Replay (Data, F);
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

      procedure Check_Error (R : Result; Name, Reason : String) is
      begin
         Assert (not R.Success, "expected error: " & Name);
         Assert (R.Fault.Kind = Invalid_Input, "error kind");
         Assert (Image (R.Fault.Name) = Name, "error input order");
         Assert (Image (R.Fault.Reason) = Reason, "error reason");
      end Check_Error;

      type Pair is record
         S, B : Real;
      end record;
      type Pairs is array (Positive range <>) of Pair;
      Samples : constant Pairs :=
        [(0.0, 1.0), (1.0E-8, 100.0), (1.0, 1.0),
         (5.0, 10.0), (10.0, 3.0), (1.0E-4, 100.0)];
      function Bits is new Ada.Unchecked_Conversion
        (Real, Interfaces.Unsigned_64);
      --  Use the proper bit width below; this instance is only for f64.
   begin
      Check_Rows ("asimov_discovery_z", 22, 7);
      Check_Rows ("asimov_discovery_z_unc", 19, 4);
      Check_Rows ("asimov_exclusion_z", 15, 3);
      for P of Samples loop
         declare
            Plain : constant Result := Asimov_Discovery_Z (P.S, P.B);
            Unc : constant Result := Asimov_Discovery_Z_Unc (P.S, P.B, 0.0);
         begin
            Assert (Plain.Success and then Unc.Success, "zero uncertainty");
            Assert (Plain.Value = Unc.Value, "zero uncertainty value");
         end;
      end loop;
      Check_Error (Asimov_Discovery_Z_Unc (-1.0, 0.0, -1.0),
                   "s", "must be at least 0");
      Check_Error (Asimov_Discovery_Z_Unc (0.0, 0.0, -1.0),
                   "b", "must be above 0");
      Check_Error (Asimov_Discovery_Z_Unc (0.0, 1.0, -1.0),
                   "sigma_b", "must be at least 0");
      Check_Error (Asimov_Discovery_Z (Ops.Not_A_Number, 0.0),
                   "s", "must be finite");
      Check_Error (Asimov_Exclusion_Z (0.0, Ops.Infinity),
                   "b", "must be finite");
      Check_Error (Asimov_Discovery_Z_Unc (0.0, 1.0, Ops.Infinity),
                   "sigma_b", "must be finite");
   end Check_Type;

   procedure Check_Float is new Check_Type (Float, "cases_f32.tsv");
   procedure Check_Long is new Check_Type (Long_Float, "cases.tsv");

   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Check_Float;
      Check_Long;
   end Test_Replay;

   procedure Test_Properties (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package API is new Ricemath_Phys_Stats.Asimov (Long_Float);
      use API;
      type Reals is array (Positive range <>) of Long_Float;
      Signals : constant Reals := [1.0E-8, 1.0E-4, 0.1, 1.0, 10.0];
      Uncertainties : constant Reals := [0.1, 1.0, 3.0, 10.0];
      Rising : constant Reals := [0.5, 1.0, 2.0, 4.0];
      Prev : Long_Float := Long_Float'Last;
      function Bits is new Ada.Unchecked_Conversion
        (Long_Float, Interfaces.Unsigned_64);
      use type Interfaces.Unsigned_64;
   begin
      for S of Signals loop
         declare
            D : constant Result := Asimov_Discovery_Z (S, 100.0);
            E : constant Result := Asimov_Exclusion_Z (S, 100.0);
         begin
            Assert (D.Success and then E.Success, "known background");
            Assert (D.Value > E.Value and then E.Value > 0.0, "Z0 > Z1 > 0");
            if S <= 1.0E-8 then
               Assert (abs (D.Value - S / 10.0) <= 1.0E-6 * S / 10.0,
                       "discovery leading term");
               Assert (abs (E.Value - S / 10.0) <= 1.0E-6 * S / 10.0,
                       "exclusion leading term");
            end if;
         end;
      end loop;
      for Sigma of Uncertainties loop
         declare
            R : constant Result := Asimov_Discovery_Z_Unc (5.0, 10.0, Sigma);
         begin
            Assert (R.Success and then R.Value < Prev, "uncertainty lowers Z");
            Prev := R.Value;
         end;
      end loop;
      Prev := 0.0;
      for S of Rising loop
         declare
            R : constant Result := Asimov_Discovery_Z (S, 3.0);
         begin
            Assert (R.Success and then R.Value > Prev, "signal raises Z");
            Prev := R.Value;
         end;
      end loop;
      declare
         S : constant Long_Float := 1.0E-12;
         Want : constant Long_Float := S * (1.0 - S / 6.0);
         R : constant Result := Asimov_Discovery_Z (S, 1.0);
         Plain : constant Result := Asimov_Discovery_Z (5.0, 10.0);
         Tiny : constant Result := Asimov_Discovery_Z_Unc (5.0, 10.0, 1.0E-200);
      begin
         Assert (R.Success and then abs (R.Value - Want)
                 <= 4.0 * Long_Float'Model_Epsilon * Want, "tiny signal digits");
         Assert (Plain.Success and then Tiny.Success, "underflow fallback");
         Assert (Bits (Plain.Value) = Bits (Tiny.Value), "underflow same bits");
      end;
   end Test_Properties;

   overriding
   procedure Register_Tests (T : in out Asimov_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Replay'Access, "f64/f32 replay and errors");
      Register_Routine (T, Test_Properties'Access, "Rust Asimov properties");
   end Register_Tests;

   overriding
   function Name (T : Asimov_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Asimov");
   end Name;

end Asimov_Tests;
