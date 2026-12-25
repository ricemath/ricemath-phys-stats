with AUnit.Test_Cases;
--  SPARK_Mode is Off: tests compare IEEE float values.

package Z_Bi_Fc_Gauss_Tests
  with SPARK_Mode => Off
is
   type Z_Bi_Fc_Gauss_Case is new AUnit.Test_Cases.Test_Case with null record;
   overriding
   procedure Register_Tests (T : in out Z_Bi_Fc_Gauss_Case);
   overriding
   function Name (T : Z_Bi_Fc_Gauss_Case) return AUnit.Message_String;
end Z_Bi_Fc_Gauss_Tests;
