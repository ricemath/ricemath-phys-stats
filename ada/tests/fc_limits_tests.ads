with AUnit.Test_Cases;
--  SPARK_Mode is Off: tests compare IEEE float values.

package Fc_Limits_Tests
  with SPARK_Mode => Off
is
   type Fc_Limits_Case is new AUnit.Test_Cases.Test_Case with null record;
   overriding
   procedure Register_Tests (T : in out Fc_Limits_Case);
   overriding
   function Name (T : Fc_Limits_Case) return AUnit.Message_String;
end Fc_Limits_Tests;
