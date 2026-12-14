--  Reader for the tab-separated fixture files of tests/fixtures/.
--  Same rules as the Rust reader in tests/common/mod.rs and the Go reader:
--  comment lines start with '#', the first other line holds the column names,
--  a dash is an absent value, NaN and the infinities are numbers.
--  An error is a value: the reader never raises.

with Ada.Strings.Unbounded;
with Ada.Containers.Vectors;

package Fixture is

   use Ada.Strings.Unbounded;

   type Row is record
      Line   : Positive := 1;
      --  Line number in the file, counted from 1.
      Fields : Unbounded_String;
      --  The whole line; split with Field.
   end record;

   package Row_Vectors is new Ada.Containers.Vectors (Positive, Row);

   type Table is record
      Columns : Unbounded_String;
      Rows    : Row_Vectors.Vector;
   end record;

   type Read_Result is record
      Ok      : Boolean := False;
      Message : Unbounded_String;
      --  When not Ok: the text, with the file name and the line number.
      Data    : Table;
   end record;

   function Read (Path : String) return Read_Result;

   function Column_Count (T : Table) return Natural;

   function Field (Line : String; Index : Positive) return String;
   --  The field Index (from 1) of a tab-separated line; empty when absent.

   function Number (Text : String; Ok : out Boolean) return Long_Float;
   --  Parses like Rust f64::from_str: "nan", "inf", "-inf", "infinity", the
   --  decimal forms. Ok is False for a dash, an empty field or bad text.

   function Bits (X : Long_Float) return Long_Long_Integer;
   --  The IEEE bit pattern of X as a signed 64-bit value.

end Fixture;
