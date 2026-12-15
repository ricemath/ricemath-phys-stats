--  Statistics for counting experiments: errors are values, not exceptions.

package Ricemath_Phys_Stats
  with SPARK_Mode => On, Pure
is

   Version : constant String := "0.1.2";
   --  Equals the version in Cargo.toml.

   Max_Count : constant := 1_000_000;
   --  Largest count that a function accepts.

   Max_Mean : constant := 10_000_000;
   --  Largest mean that a function accepts.

   Max_Text : constant := 96;

   subtype Text_Length is Natural range 0 .. Max_Text;

   type Text is record
      Length : Text_Length := 0;
      Data   : String (1 .. Max_Text) := [others => ' '];
   end record;

   function To_Text (S : String) return Text
   with Pre => S'Length <= Max_Text and then S'First = 1;

   function Image (T : Text) return String
   with Post => Image'Result'Length = T.Length;

   type Error_Kind is (Invalid_Input, No_Value);

   --  Same variants as the Rust Error enum.
   type Error (Kind : Error_Kind := Invalid_Input) is record
      Reason : Text;
      case Kind is
         when Invalid_Input =>
            Name : Text;

         when No_Value =>
            null;
      end case;
   end record;

   function Invalid (Name, Reason : String) return Error
   with
     Pre =>
       Name'Length <= Max_Text
       and then Reason'Length <= Max_Text
       and then Name'First = 1
       and then Reason'First = 1;

   function No_Value_Error (Reason : String) return Error
   with Pre => Reason'Length <= Max_Text and then Reason'First = 1;

   function Display (E : Error) return String;
   --  The Rust Display text of the error.

end Ricemath_Phys_Stats;
