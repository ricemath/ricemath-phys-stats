--  Test code: the replay helper. It has the comparison rules of the Rust
--  replay (tests/common/mod.rs):
--    route O: |y - o| <= k * eps * scale (a row with scale 0 gives o exactly);
--    route X, where the row has an x: |y - x| <= k * eps * scale + |x - o|.
--  A row with a value in column error must give that error.

with Ada.Containers.Vectors;
with Ada.Strings.Unbounded;

with Fixture_Reader;
with Ricemath_Phys_Stats;

package Fixture_Replay is

   use Ada.Strings.Unbounded;

   Max_Values : constant := 8;

   type Fixture_Case is record
      Function_Name : Unbounded_String;
      Label         : Unbounded_String;
      Args          : Fixture_Reader.Field_Vectors.Vector;
      Index         : Natural := 0;
      Error         : Unbounded_String;
      O, Scale, K   : Long_Float := 0.0;
      X             : Long_Float := 0.0;
      Has_X         : Boolean := False;
   end record;

   package Case_Vectors is new
     Ada.Containers.Vectors (Positive, Fixture_Case);

   function Arg (C : Fixture_Case; I : Positive) return Long_Float;
   --  Float argument I of column args (NaN when missing).

   function Count (C : Fixture_Case; I : Positive) return Natural;
   --  Count argument I (Natural'Last when missing or not a count).

   type Value_Array is array (1 .. Max_Values) of Long_Float;

   type Outcome is record
      Failed : Boolean := False;
      Error  : Ricemath_Phys_Stats.Error;
      Count  : Natural := 0;
      Values : Value_Array := [others => 0.0];
   end record;
   --  What a function under test gives for one case.

   type Report is record
      Rows, Error_Rows, X_Rows, Failures : Natural := 0;
      Worst   : Long_Float := 0.0;
      Message : Unbounded_String;
   end record;

   function Cases (Path : String) return Case_Vectors.Vector;
   --  Reads the rows and checks the column names.

   function Fixture_Name (Is_Float : Boolean) return String;
   --  cases_f32.tsv for Float, else cases.tsv.

   generic
      Epsilon : Long_Float;
      --  Epsilon of the type under test.
      with function Eval (C : Fixture_Case) return Outcome;
   function Replay
     (All_Cases : Case_Vectors.Vector; Function_Name : String) return Report;
   --  Report.Failures is the number of failed checks; Message lists them.

end Fixture_Replay;
