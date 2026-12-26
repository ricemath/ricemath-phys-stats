with Ricemath_Phys_Stats.Float_Ops;

package body Ricemath_Phys_Stats.Checks
  with SPARK_Mode => Off
is
   package Ops is new Ricemath_Phys_Stats.Float_Ops (Real);

   function Bad (Name, Reason : String) return Verdict is
   begin
      goto L;
      <<L>>
      return (False, Invalid (Name, Reason));
   end Bad;

   function Check_Count (Name : String; N : Natural) return Verdict
   is (if N <= Max_Count
       then (Ok => True)
       else Bad (Name, "must be at most 1e6"));

   function Check_Finite (Name : String; V : Real) return Verdict
   is (if Ops.Is_Finite (V)
       then (Ok => True)
       else Bad (Name, "must be finite"));

   function Check_Nonneg (Name : String; V : Real) return Verdict
   is (if not Ops.Is_Finite (V)
       then Check_Finite (Name, V)
       elsif V >= 0.0
       then (Ok => True)
       else Bad (Name, "must be at least 0"));

   function Check_Positive (Name : String; V : Real) return Verdict
   is (if not Ops.Is_Finite (V)
       then Check_Finite (Name, V)
       elsif V > 0.0
       then (Ok => True)
       else Bad (Name, "must be above 0"));

   function Check_Mean (Name : String; V : Real) return Verdict
   is (if not Ops.Is_Finite (V) or else V < 0.0
       then Check_Nonneg (Name, V)
       elsif V <= Real (Max_Mean)
       then (Ok => True)
       else Bad (Name, "must be at most 1e7"));

   function Check_Level (Name : String; V : Real) return Verdict
   is (if not Ops.Is_Finite (V)
       then Check_Finite (Name, V)
       elsif V > 0.0 and then V < 1.0
       then (Ok => True)
       else Bad (Name, "must be above 0 and below 1"));
end Ricemath_Phys_Stats.Checks;
