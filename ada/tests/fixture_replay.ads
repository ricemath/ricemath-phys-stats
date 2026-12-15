--  Test code: the replay helper, with the rules of the Rust replay:
--    route O: |y - o| <= k * eps * scale;
--    route X, where the row has an x: |y - x| <= k * eps * scale + |x - o|.
--  A row with a value in column error must give that error.
with Ada.Containers.Vectors;
with Ada.Strings.Unbounded;
with Fixture_Reader;
with Ricemath_Phys_Stats;
package Fixture_Replay is
   use Ada.Strings.Unbounded;
   type Fixture_Case is record
      Function_Name, Label, Error : Unbounded_String;
      Args        : Fixture_Reader.Field_Vectors.Vector;
      Index       : Natural := 0;
      O, Scale, K : Long_Float := 0.0;
      X           : Long_Float := 0.0;
      Has_X       : Boolean := False;
   end record;
   package Case_Vectors is new
     Ada.Containers.Vectors (Positive, Fixture_Case);
   type Value_Array is array (1 .. 8) of Long_Float;
   type Outcome is record  --  What a function under test gives for a case.
      Failed : Boolean := False;
      Error  : Ricemath_Phys_Stats.Error;
      Count  : Natural := 0;
      Values : Value_Array := [others => 0.0];
   end record;
   type Report is record
      Rows, Failures : Natural := 0;
      Message        : Unbounded_String;  --  One line for each failure.
   end record;
   function Cases (Path : String) return Case_Vectors.Vector;
   --  Reads the rows and checks the column names.
   generic
      Epsilon : Long_Float;  --  Epsilon of the type under test.
      with function Eval (C : Fixture_Case) return Outcome;
   function Replay
     (All_Cases : Case_Vectors.Vector; Function_Name : String) return Report;
end Fixture_Replay;
