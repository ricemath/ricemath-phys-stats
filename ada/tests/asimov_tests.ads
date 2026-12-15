with AUnit.Test_Cases;

--  SPARK_Mode is Off: tests compare IEEE float values and representations.

package Asimov_Tests
  with SPARK_Mode => Off
is

   type Asimov_Case is new AUnit.Test_Cases.Test_Case with null record;

   overriding
   procedure Register_Tests (T : in out Asimov_Case);

   overriding
   function Name (T : Asimov_Case) return AUnit.Message_String;

end Asimov_Tests;
