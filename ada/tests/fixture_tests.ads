--  Tests of the fixture reader, the replay helper and the float helpers.

with AUnit.Test_Cases;

package Fixture_Tests is

   type Fixture_Case is new AUnit.Test_Cases.Test_Case with null record;

   overriding
   procedure Register_Tests (T : in out Fixture_Case);

   overriding
   function Name (T : Fixture_Case) return AUnit.Message_String;

end Fixture_Tests;
