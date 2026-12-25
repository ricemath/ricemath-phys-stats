with Ada.Command_Line;
with AUnit.Assertions;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Cases;
with AUnit.Test_Suites;
with Fixture_Tests;
with Asimov_Tests;
with Poisson_Tests;
with Cls_Counting_Tests;
with Fc_Limits_Tests;
with Doc_Tests;
with Fraction_Cash_Tests;
with Count_Ratio_Tests;
with Uncertain_Tests;
with Z_Bi_Fc_Gauss_Tests;
with Ricemath_Phys_Stats;

procedure Run_Tests is
   use AUnit.Assertions;
   use Ricemath_Phys_Stats;
   use type AUnit.Status;

   type Basic_Case is new AUnit.Test_Cases.Test_Case with null record;

   overriding
   procedure Register_Tests (T : in out Basic_Case);

   overriding
   function Name (T : Basic_Case) return AUnit.Message_String;

   generic
      type Real is digits <>;
   procedure Check_Constants (Label : String);

   procedure Check_Constants (Label : String) is
   begin
      Assert (Real (Max_Count) = 1.0E6, "Max_Count " & Label);
      Assert (Real (Max_Mean) = 1.0E7, "Max_Mean " & Label);
   end Check_Constants;

   procedure Check_Float is new Check_Constants (Float);
   procedure Check_Long is new Check_Constants (Long_Float);

   procedure Test_Version (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Version = "0.1.2", "Version differs from Cargo.toml");
   end Test_Version;

   procedure Test_Texts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert
        (Display (Invalid ("mu", "must be at least 0"))
         = "invalid input mu: must be at least 0",
         "InvalidInput text");
      Assert
        (Display (No_Value_Error ("p-value underflows to 0"))
         = "no value: p-value underflows to 0",
         "NoValue text");
   end Test_Texts;

   procedure Test_Constants (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Check_Float ("Float");
      Check_Long ("Long_Float");
   end Test_Constants;

   procedure Register_Tests (T : in out Basic_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine
        (T, Test_Version'Unrestricted_Access, "Version equals Cargo.toml");
      Register_Routine
        (T, Test_Texts'Unrestricted_Access, "Error texts equal Rust");
      Register_Routine
        (T, Test_Constants'Unrestricted_Access, "Constants equal Rust");
   end Register_Tests;

   function Name (T : Basic_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Basic");
   end Name;

   Test    : aliased Basic_Case;
   Files   : aliased Fixture_Tests.Fixture_Case;
   Asimov  : aliased Asimov_Tests.Asimov_Case;
   Poisson : aliased Poisson_Tests.Poisson_Case;
   Cls     : aliased Cls_Counting_Tests.Cls_Counting_Case;
   Fc      : aliased Fc_Limits_Tests.Fc_Limits_Case;
   Docs    : aliased Doc_Tests.Doc_Case;
   Frac    : aliased Fraction_Cash_Tests.Fraction_Cash_Case;
   Crt     : aliased Count_Ratio_Tests.Count_Ratio_Case;
   Unc     : aliased Uncertain_Tests.Uncertain_Case;
   Zbi     : aliased Z_Bi_Fc_Gauss_Tests.Z_Bi_Fc_Gauss_Case;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      S : constant AUnit.Test_Suites.Access_Test_Suite :=
        AUnit.Test_Suites.New_Suite;
   begin
      S.Add_Test (Test'Unchecked_Access);
      S.Add_Test (Files'Unchecked_Access);
      S.Add_Test (Asimov'Unchecked_Access);
      S.Add_Test (Poisson'Unchecked_Access);
      S.Add_Test (Cls'Unchecked_Access);
      S.Add_Test (Fc'Unchecked_Access);
      S.Add_Test (Docs'Unchecked_Access);
      S.Add_Test (Frac'Unchecked_Access);
      S.Add_Test (Crt'Unchecked_Access);
      S.Add_Test (Unc'Unchecked_Access);
      S.Add_Test (Zbi'Unchecked_Access);
      return S;
   end Suite;

   function Runner is new AUnit.Run.Test_Runner_With_Status (Suite);

   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   if Runner (Reporter) /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Run_Tests;
