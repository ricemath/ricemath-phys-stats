with AUnit.Test_Cases;
--  SPARK_Mode is Off: tests compare IEEE float values.

package Count_Ratio_Tests
  with SPARK_Mode => Off
is
   type Count_Ratio_Case is new AUnit.Test_Cases.Test_Case with null record;
   overriding
   procedure Register_Tests (T : in out Count_Ratio_Case);
   overriding
   function Name (T : Count_Ratio_Case) return AUnit.Message_String;
end Count_Ratio_Tests;
