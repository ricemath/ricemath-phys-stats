--  Input checks of the Rust crate::error helpers, with the same texts.
--  SPARK_Mode is Off: IEEE arithmetic includes nonfinite values.

generic
   type Real is digits <>;
package Ricemath_Phys_Stats.Checks with SPARK_Mode => Off, Pure is
   --  Ok is True when the input passes; else Fault holds the error.
   type Verdict (Ok : Boolean := True) is record
      case Ok is
         when True =>
            null;

         when False =>
            Fault : Error;
      end case;
   end record;
   --  Count at most Max_Count; Name is the input name.
   function Check_Count (Name : String; N : Natural) return Verdict;
   --  Finite value.
   function Check_Finite (Name : String; V : Real) return Verdict;
   --  Finite value, at least 0.
   function Check_Nonneg (Name : String; V : Real) return Verdict;
   --  Finite value above 0.
   function Check_Positive (Name : String; V : Real) return Verdict;
   --  Finite value in [0, Max_Mean].
   function Check_Mean (Name : String; V : Real) return Verdict;
   --  Finite value in (0, 1).
   function Check_Level (Name : String; V : Real) return Verdict;
end Ricemath_Phys_Stats.Checks;
