with Ada.Characters.Handling;
with Ada.Containers;
with Ada.Environment_Variables;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ricemath_Phys_Stats.Float_Ops;

package body Fixture_Reader is

   use type Ada.Containers.Count_Type;

   package Ops is new Ricemath_Phys_Stats.Float_Ops (Long_Float);

   function Fixture_Dir return String
   is (if Ada.Environment_Variables.Exists ("FIXTURE_DIR")
       then Ada.Environment_Variables.Value ("FIXTURE_DIR")
       else "tests/fixtures");

   function Split
     (Line : String; Separator : Character) return Field_Vectors.Vector
   is
      Result : Field_Vectors.Vector;
      Start  : Positive := Line'First;
   begin
      for I in Line'Range loop
         if Line (I) = Separator then
            Result.Append (To_Unbounded_String (Line (Start .. I - 1)));
            Start := I + 1;
         end if;
      end loop;
      Result.Append (To_Unbounded_String (Line (Start .. Line'Last)));
      return Result;
   end Split;

   function Parse_Float (Field : String) return Long_Float is
      Text : constant String :=
        Ada.Characters.Handling.To_Lower
          (Ada.Strings.Fixed.Trim (Field, Ada.Strings.Both));
   begin
      return
        (if Text in "-" | "nan"
         then Ops.Not_A_Number
         elsif Text in "inf" | "+inf"
         then Ops.Infinity
         elsif Text = "-inf"
         then -Ops.Infinity
         else Long_Float'Value (Text));
   exception
      when Constraint_Error =>
         raise Fixture_Error with "bad number """ & Field & """";
   end Parse_Float;

   function Read (Path : String) return Table is
      File   : Ada.Text_IO.File_Type;
      Result : Table;
      Number : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line   : constant String := Ada.Text_IO.Get_Line (File);
            Fields : Field_Vectors.Vector;
         begin
            Number := Number + 1;
            if Line'Length = 0 or else Line (Line'First) /= '#' then
               Fields := Split (Line, ASCII.HT);
               if Result.Columns.Is_Empty then
                  Result.Columns := Fields;
               elsif Fields.Length /= Result.Columns.Length then
                  raise Fixture_Error
                    with
                      Path
                      & " line"
                      & Number'Image
                      & ": got"
                      & Fields.Length'Image
                      & " fields, want"
                      & Result.Columns.Length'Image;
               else
                  Result.Rows.Append (Fields);
               end if;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      return Result;
   exception
      when Ada.Text_IO.Name_Error | Ada.Text_IO.Use_Error =>
         raise Fixture_Error with Path & ": cannot open";
   end Read;

end Fixture_Reader;
