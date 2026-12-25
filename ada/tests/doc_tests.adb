with Ada.Characters.Latin_1;
with Ada.Directories;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions;
with Doc_Example;

package body Doc_Tests is

   use Ada.Strings.Unbounded;
   use AUnit.Assertions;

   Page : constant String := "docs/ada.md";
   LF   : constant Character := Ada.Characters.Latin_1.LF;

   function Read_File (Path : String) return String is
      File   : Ada.Text_IO.File_Type;
      Result : Unbounded_String;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Append (Result, Ada.Text_IO.Get_Line (File) & LF);
      end loop;
      Ada.Text_IO.Close (File);
      return To_String (Result);
   end Read_File;

   --  The text of the fenced block that follows Marker, with a final LF.
   function Block (Text, Marker : String) return String is
      Start : constant Natural := Ada.Strings.Fixed.Index (Text, Marker);
      Open  : Natural;
      Close : Natural;
   begin
      Assert (Start > 0, "docs/ada.md has no marker " & Marker);
      Open := Ada.Strings.Fixed.Index (Text, "```", Start);
      Open := Ada.Strings.Fixed.Index (Text, "" & LF, Open) + 1;
      Close := Ada.Strings.Fixed.Index (Text, LF & "```", Open - 1);
      return Text (Open .. Close);
   end Block;

   function Line_Of (Text : String; Number : Positive) return String is
      First : Positive := Text'First;
      Stop  : Natural;
   begin
      for K in 2 .. Number loop
         Stop := Ada.Strings.Fixed.Index (Text, "" & LF, First);
         exit when Stop = 0;
         First := Stop + 1;
      end loop;
      Stop := Ada.Strings.Fixed.Index (Text, "" & LF, First);
      return Text (First .. (if Stop = 0 then Text'Last else Stop - 1));
   end Line_Of;

   --  Fails with the number and the text of the first line that differs.
   procedure Assert_Same (Want, Got, Label : String) is
      Lines : constant Positive :=
        Ada.Strings.Fixed.Count (Want & Got, "" & LF) + 1;
   begin
      for N in 1 .. Lines loop
         Assert
           (Line_Of (Want, N) = Line_Of (Got, N),
            Label
            & " differs at line"
            & N'Image
            & ": page has """
            & Line_Of (Want, N)
            & """ but the program gives """
            & Line_Of (Got, N)
            & """");
      end loop;
   end Assert_Same;

   procedure Test_Output (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert_Same
        (Block (Read_File (Page), "<!-- example-output -->"),
         Doc_Example.Run,
         "docs/ada.md output");
   end Test_Output;

   procedure Test_Code (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert_Same
        (Block (Read_File (Page), "<!-- example-code -->"),
         Read_File ("ada/examples/doc_example.adb"),
         "docs/ada.md code");
   end Test_Code;

   --  Each public function of the generic packages has a section.
   procedure Test_Functions (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Text     : constant String := Read_File (Page);
      Search   : Ada.Directories.Search_Type;
      Item     : Ada.Directories.Directory_Entry_Type;
      Internal : constant String :=
        " bd0 cdf sf lower upper pmf to_text image invalid no_value_error"
        & " display suite quantile_unchecked ";
   begin
      Ada.Directories.Start_Search (Search, "ada/src", "*-*.ads");
      while Ada.Directories.More_Entries (Search) loop
         Ada.Directories.Get_Next_Entry (Search, Item);
         if Ada.Directories.Simple_Name (Item)
            not in "ricemath_phys_stats-float_ops.ads"
                 | "ricemath_phys_stats-checks.ads"
         then
            declare
               Spec : constant String :=
                 Read_File (Ada.Directories.Full_Name (Item));
               Pos  : Natural := 1;
               Next : Natural;
            begin
               loop
                  Next := Ada.Strings.Fixed.Index (Spec, "   function ", Pos);
                  exit when Next = 0;
                  declare
                     First : constant Positive := Next + 12;
                     Stop  : Positive := First;
                  begin
                     while Spec (Stop) not in ' ' | '(' | LF loop
                        Stop := Stop + 1;
                     end loop;
                     declare
                        Name  : constant String := Spec (First .. Stop - 1);
                        Lower : String := Name;
                     begin
                        for C of Lower loop
                           if C in 'A' .. 'Z' then
                              C := Character'Val (Character'Pos (C) + 32);
                           end if;
                        end loop;
                        if Ada.Strings.Fixed.Index
                             (Internal, " " & Lower & " ")
                          = 0
                        then
                           Assert
                             (Ada.Strings.Fixed.Index
                                (Text, "### " & Lower & LF)
                              > 0,
                              "docs/ada.md has no section for " & Lower);
                        end if;
                     end;
                     Pos := Stop;
                  end;
               end loop;
            end;
         end if;
      end loop;
      Ada.Directories.End_Search (Search);
   end Test_Functions;

   procedure Register_Tests (T : in out Doc_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine
        (T, Test_Output'Access, "Page output equals the example program");
      Register_Routine
        (T, Test_Code'Access, "Page code equals the example file");
      Register_Routine
        (T, Test_Functions'Access, "Page names every public function");
   end Register_Tests;

   function Name (T : Doc_Case) return AUnit.Message_String
   is (AUnit.Format ("Ada page"));

end Doc_Tests;
