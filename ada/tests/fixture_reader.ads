--  Test code: reads the tab-separated fixture files of tests/fixtures/.
--  Comment lines start with '#'. The first other line holds the columns.
--  A field "-" is absent. Numbers may be nan, inf, +inf or -inf.

with Ada.Containers.Vectors;
with Ada.Strings.Unbounded;

package Fixture_Reader is

   use Ada.Strings.Unbounded;

   Fixture_Error : exception;
   --  The message names the file and the line.

   package Field_Vectors is new
     Ada.Containers.Vectors (Positive, Unbounded_String);

   package Row_Vectors is new
     Ada.Containers.Vectors (Positive, Field_Vectors.Vector, Field_Vectors."=");

   type Table is record
      Columns : Field_Vectors.Vector;
      Rows    : Row_Vectors.Vector;
   end record;

   function Fixture_Dir return String;
   --  The folder of the fixture files: FIXTURE_DIR or tests/fixtures.

   function Read (Path : String) return Table;
   --  Raises Fixture_Error for a row with a wrong field count.

   function Split (Line : String; Separator : Character) return
     Field_Vectors.Vector;

   function Parse_Float (Field : String) return Long_Float;
   --  "-" gives NaN. Raises Fixture_Error for a bad number.

end Fixture_Reader;
