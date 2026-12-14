with AUnit.Reporter.Text;
with AUnit.Run;
with Ada.Command_Line;
with AUnit.Test_Suites;
with AUnit.Test_Cases;
with Basic_Tests;

procedure Run_Tests is
   use type AUnit.Status;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      S : constant AUnit.Test_Suites.Access_Test_Suite :=
        AUnit.Test_Suites.New_Suite;
   begin
      S.Add_Test
        (Basic_Tests.Test_Case'
           (AUnit.Test_Cases.Test_Case with null record)'Unrestricted_Access);
      return S;
   end Suite;

   function Runner is new AUnit.Run.Test_Runner_With_Status (Suite);

   Reporter : AUnit.Reporter.Text.Text_Reporter;
   Status   : AUnit.Status;
begin
   Status := Runner (Reporter);
   if Status /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Run_Tests;
