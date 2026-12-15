with Ada.Characters.Handling;
with Ada.Containers;
with Ada.Environment_Variables;
with Ada.Strings.Fixed;
with Ada.Text_IO;

with Ricemath_Phys_Stats.Float_Ops;

package body Fixture_Reader is

   use type Ada.Containers.Count_Type;

   package Ops is new Ricemath_Phys_Stats.Float_Ops (Long_Float);

   function Fixture_Dir return String is
   begin
      if Ada.Environment_Variables.Exists ("FIXTURE_DIR") then
         return Ada.Environment_Variables.Value ("FIXTURE_DIR");
      end if;
      return "tests/fixtures";
   end Fixture_Dir;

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
      if Text = "-" or else Text = "nan" then
         return Ops.Not_A_Number;
      elsif Text = "inf" or else Text = "+inf" or else Text = "infinity" then
         return Ops.Infinity;
      elsif Text = "-inf" or else Text = "-infinity" then
         return -Ops.Infinity;
      end if;
      return Long_Float'Value (Text);
   exception
      when Constraint_Error =>
         raise Fixture_Error with "bad number """ & Field & """";
   end Parse_Float;

   function Read (Path : String) return Table is
      File   : Ada.Text_IO.File_Type;
      Result : Table;
      Number : Natural := 0;
   begin
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      exception
         when Ada.Text_IO.Name_Error | Ada.Text_IO.Use_Error =>
            raise Fixture_Error with Path & ": cannot open";
      end;
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Raw  : constant String := Ada.Text_IO.Get_Line (File);
            Line : constant String :=
              (if Raw'Length > 0 and then Raw (Raw'Last) = ASCII.CR
               then Raw (Raw'First .. Raw'Last - 1)
               else Raw);
         begin
            Number := Number + 1;
            if Line'Length = 0 or else Line (Line'First) /= '#' then
               if Result.Columns.Is_Empty then
                  if Line'Length = 0 then
                     raise Fixture_Error
                       with Path & " line" & Number'Image & ": empty header";
                  end if;
                  Result.Columns := Split (Line, ASCII.HT);
               else
                  declare
                     Fields : constant Field_Vectors.Vector :=
                       Split (Line, ASCII.HT);
                  begin
                     if Fields.Length /= Result.Columns.Length then
                        raise Fixture_Error
                          with Path & " line" & Number'Image & ": got"
                               & Fields.Length'Image & " fields, want"
                               & Result.Columns.Length'Image;
                     end if;
                     Result.Rows.Append (Fields);
                  end;
               end if;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      if Result.Columns.Is_Empty then
         raise Fixture_Error with Path & ": missing header";
      end if;
      return Result;
   end Read;

end Fixture_Reader;
