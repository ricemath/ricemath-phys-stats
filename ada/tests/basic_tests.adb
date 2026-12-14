with AUnit.Assertions;
with Ricemath_Phys_Stats;
with Ricemath_Phys_Stats.Real_Constants;

package body Basic_Tests is

   use AUnit.Assertions;
   use Ricemath_Phys_Stats;

   package Float_C is new Ricemath_Phys_Stats.Real_Constants (Float);
   package Long_C is new Ricemath_Phys_Stats.Real_Constants (Long_Float);

   procedure Test_Version (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Version = "0.1.1", "Version differs from Cargo.toml");
   end Test_Version;

   procedure Test_Texts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert
        (Display (Invalid ("mu", "must be at least 0"))
         = "invalid input mu: must be at least 0",
         "InvalidInput text");
      Assert
        (Display (No_Value_Error ("p-value underflows to 0"))
         = "no value: p-value underflows to 0",
         "NoValue text");
   end Test_Texts;

   procedure Test_Constants (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Float_C.Max_Count_Value = 1.0E6, "Max_Count Float");
      Assert (Long_C.Max_Count_Value = 1.0E6, "Max_Count Long_Float");
      Assert (Float_C.Max_Mean_Value = 1.0E7, "Max_Mean Float");
      Assert (Long_C.Max_Mean_Value = 1.0E7, "Max_Mean Long_Float");
   end Test_Constants;

   overriding
   procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Version'Access, "Version equals Cargo.toml");
      Register_Routine (T, Test_Texts'Access, "Error texts equal Rust");
      Register_Routine (T, Test_Constants'Access, "Constants equal Rust");
   end Register_Tests;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Basic");
   end Name;

end Basic_Tests;
