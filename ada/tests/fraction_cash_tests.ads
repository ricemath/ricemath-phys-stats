with AUnit.Test_Cases;
--  SPARK_Mode is Off: tests compare IEEE float values.

package Fraction_Cash_Tests
  with SPARK_Mode => Off
is
   type Fraction_Cash_Case is new AUnit.Test_Cases.Test_Case with null record;
   overriding
   procedure Register_Tests (T : in out Fraction_Cash_Case);
   overriding
   function Name (T : Fraction_Cash_Case) return AUnit.Message_String;
end Fraction_Cash_Tests;
