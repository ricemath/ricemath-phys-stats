with AUnit.Test_Cases;
--  SPARK_Mode is Off: tests exercise IEEE arithmetic and nonfinite values.

package Normal_Asymptotic_Tests
  with SPARK_Mode => Off
is
   type Normal_Asymptotic_Case is new AUnit.Test_Cases.Test_Case
   with null record;
   overriding
   procedure Register_Tests (T : in out Normal_Asymptotic_Case);
   overriding
   function Name (T : Normal_Asymptotic_Case) return AUnit.Message_String;
end Normal_Asymptotic_Tests;
