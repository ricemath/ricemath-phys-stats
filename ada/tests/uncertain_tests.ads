with AUnit.Test_Cases;
--  SPARK_Mode is Off: tests compare IEEE float values and representations.

package Uncertain_Tests
  with SPARK_Mode => Off
is
   type Uncertain_Case is new AUnit.Test_Cases.Test_Case with null record;
   overriding
   procedure Register_Tests (T : in out Uncertain_Case);
   overriding
   function Name (T : Uncertain_Case) return AUnit.Message_String;
end Uncertain_Tests;
