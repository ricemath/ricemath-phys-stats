with Ricemath_Phys_Stats.Onoff;
--  SPARK_Mode is Off: IEEE arithmetic includes nonfinite values.

generic
   type Real is digits <>;
package Ricemath_Phys_Stats.Cash with SPARK_Mode => Off, Pure is
   package On_Off is new Ricemath_Phys_Stats.Onoff (Real);
   subtype Result is On_Off.Result;
   type Count_Array is array (Positive range <>) of Natural;
   type Real_Array is array (Positive range <>) of Real;
   --  Mean and variance of the C statistic when the counts follow the model.
   type Moments is record
      Mean     : Real;
      Variance : Real;
   end record;
   type Moments_Result (Success : Boolean := False) is record
      case Success is
         when True =>
            Value : Moments;

         when False =>
            Fault : Error;
      end case;
   end record;
   --  2*sum(m-n*ln(m)): the Cash statistic of binned counts against a model
   --  of expected counts. No units. Invalid_Input: counts has at least 1
   --  element, model has its length, then each count <= Max_Count and each
   --  model value in [0, Max_Mean]. No_Value: a zero model in a bin with a
   --  positive count, or a nonfinite sum.
   function Cash (Counts : Count_Array; Model : Real_Array) return Result;
   --  2*sum(m-n+n*ln(n/m)): the C statistic. Errors as Cash.
   function Cstat (Counts : Count_Array; Model : Real_Array) return Result;
   --  Mean and variance of Cstat when the counts follow the model.
   --  Invalid_Input: model has at least 1 element, each value in
   --  (0, 900000]. No_Value: a nonfinite result.
   function Cstat_Expected (Model : Real_Array) return Moments_Result;
   --  Sum of Onoff_Q over the bins: the W statistic. Tau is the exposure
   --  ratio and Model_Signal holds on-region counts. Invalid_Input: on_counts
   --  has at least 1 element, off_counts and model_signal have its length,
   --  then the inputs of Onoff_Q. No_Value as Onoff_Q.
   function Wstat
     (On_Counts, Off_Counts : Count_Array;
      Tau                   : Real;
      Model_Signal          : Real_Array) return Result;
end Ricemath_Phys_Stats.Cash;
