with Ada.Characters.Handling;
with Ada.Characters.Latin_1;
with Ada.Text_IO;
with Ada.Unchecked_Conversion;
with Interfaces.C;
with Interfaces.C.Strings;

package body Fixture is

   Tab : constant Character := Ada.Characters.Latin_1.HT;

   function Count_Tabs (S : String) return Natural is
      N : Natural := 0;
   begin
      for C of S loop
         if C = Tab then
            N := N + 1;
         end if;
      end loop;
      return N;
   end Count_Tabs;

   function Column_Count (T : Table) return Natural is
   begin
      return Count_Tabs (To_String (T.Columns)) + 1;
   end Column_Count;

   function Field (Line : String; Index : Positive) return String is
      First : Positive := Line'First;
      Seen  : Positive := 1;
   begin
      for I in Line'Range loop
         if Line (I) = Tab then
            if Seen = Index then
               return Line (First .. I - 1);
            end if;
            Seen := Seen + 1;
            First := I + 1;
         end if;
      end loop;
      if Seen = Index then
         return Line (First .. Line'Last);
      end if;
      return "";
   end Field;

   function Strip_CR (S : String) return String is
   begin
      if S'Length > 0 and then S (S'Last) = Ada.Characters.Latin_1.CR then
         return S (S'First .. S'Last - 1);
      end if;
      return S;
   end Strip_CR;

   function Read (Path : String) return Read_Result is
      use Ada.Text_IO;
      File    : File_Type;
      Result  : Read_Result;
      Line_No : Natural := 0;
      Header  : Boolean := False;

      procedure Fail (Text : String) is
      begin
         Result.Ok := False;
         Result.Message := To_Unbounded_String (Text);
      end Fail;
   begin
      Open (File, In_File, Path);
      while not End_Of_File (File) loop
         declare
            Line : constant String := Strip_CR (Get_Line (File));
         begin
            Line_No := Line_No + 1;
            if Line'Length > 0 and then Line (Line'First) = '#' then
               null;
            elsif not Header then
               if Line = "" then
                  Fail ("fixture " & Path & ": empty header");
                  Close (File);
                  return Result;
               end if;
               Result.Data.Columns := To_Unbounded_String (Line);
               Header := True;
            elsif Count_Tabs (Line) + 1 /= Column_Count (Result.Data) then
               Fail
                 ("fixture "
                  & Path
                  & " line"
                  & Line_No'Image
                  & ": got"
                  & Natural'Image (Count_Tabs (Line) + 1)
                  & " fields, want"
                  & Natural'Image (Column_Count (Result.Data)));
               Close (File);
               return Result;
            else
               Result.Data.Rows.Append
                 (New_Item =>
                    Row'
                      (Line => Line_No, Fields => To_Unbounded_String (Line)));
            end if;
         end;
      end loop;
      Close (File);
      if Header then
         Result.Ok := True;
      else
         Fail ("fixture " & Path & ": missing header");
      end if;
      return Result;
   exception
      when Name_Error | Use_Error =>
         Fail ("fixture " & Path & ": cannot open");
         return Result;
   end Read;

   function C_Strtod
     (Text : Interfaces.C.Strings.chars_ptr;
      Stop : access Interfaces.C.Strings.chars_ptr) return Interfaces.C.double
   with Import, Convention => C, External_Name => "strtod";
   --  The C library rounds correctly; the Ada 'Value does not promise it.

   function Valid_Number_Text (Text : String) return Boolean is
      Lower : constant String := Ada.Characters.Handling.To_Lower (Text);
      First : Integer := Lower'First;
   begin
      if Lower'Length = 0 then
         return False;
      end if;
      if Lower (First) = '+' or else Lower (First) = '-' then
         First := First + 1;
      end if;
      if Lower (First .. Lower'Last) in "nan" | "inf" | "infinity" then
         return True;
      end if;
      for C of Lower loop
         if C not in '0' .. '9' | '+' | '-' | '.' | 'e' then
            return False;
         end if;
      end loop;
      return First <= Lower'Last;
   end Valid_Number_Text;

   function Number (Text : String; Ok : out Boolean) return Long_Float is
      use Interfaces.C.Strings;
      Ptr  : chars_ptr;
      Stop : aliased chars_ptr;
      V    : Interfaces.C.double;
   begin
      Ok := False;
      if not Valid_Number_Text (Text) then
         return 0.0;
      end if;
      Ptr := New_String (Text);
      V := C_Strtod (Ptr, Stop'Access);
      Ok := Value (Stop) = "";
      Free (Ptr);
      return (if Ok then Long_Float (V) else 0.0);
   end Number;

   function Bits (X : Long_Float) return Long_Long_Integer is
      function Convert is new
        Ada.Unchecked_Conversion (Long_Float, Long_Long_Integer);
   begin
      return Convert (X);
   end Bits;

end Fixture;
