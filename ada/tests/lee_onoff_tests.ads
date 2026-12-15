with AUnit.Test_Cases;
--  SPARK_Mode is Off: tests exercise IEEE arithmetic.

package Lee_Onoff_Tests
  with SPARK_Mode => Off
is
   type Test_Case is new AUnit.Test_Cases.Test_Case with null record;
   overriding
   procedure Register_Tests (T : in out Test_Case);
   overriding
   function Name (T : Test_Case) return AUnit.Message_String;
end Lee_Onoff_Tests;
