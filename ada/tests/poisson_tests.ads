with AUnit.Test_Cases;
--  SPARK_Mode is Off: tests compare IEEE float values.

package Poisson_Tests
  with SPARK_Mode => Off
is
   type Poisson_Case is new AUnit.Test_Cases.Test_Case with null record;
   overriding
   procedure Register_Tests (T : in out Poisson_Case);
   overriding
   function Name (T : Poisson_Case) return AUnit.Message_String;
end Poisson_Tests;
