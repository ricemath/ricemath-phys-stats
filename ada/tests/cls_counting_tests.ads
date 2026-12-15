with AUnit.Test_Cases;
--  SPARK_Mode is Off: tests compare IEEE float values.

package Cls_Counting_Tests
  with SPARK_Mode => Off
is
   type Cls_Counting_Case is new AUnit.Test_Cases.Test_Case with null record;
   overriding
   procedure Register_Tests (T : in out Cls_Counting_Case);
   overriding
   function Name (T : Cls_Counting_Case) return AUnit.Message_String;
end Cls_Counting_Tests;
