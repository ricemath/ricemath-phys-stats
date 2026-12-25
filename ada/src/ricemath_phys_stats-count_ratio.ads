--  SPARK_Mode is Off: IEEE arithmetic includes nonfinite values.

generic
   type Real is digits <>;
package Ricemath_Phys_Stats.Count_Ratio with SPARK_Mode => Off, Pure is
   --  The method that gives the limits of the binomial fraction a / (a + b).
   --  Prior_A and Prior_B are read only by Bayes.
   type Method_Kind is (Exact, Wilson, Bayes);
   type Ratio_Method is record
      Kind    : Method_Kind := Exact;
      Prior_A : Real := 1.0;
      Prior_B : Real := 1.0;
   end record;
   --  Limits of a ratio. Low is always present. High is present only when
   --  Has_High is True; Has_High False means that the upper limit does not
   --  exist (b = 0 with Exact and Wilson), and there is no High to read.
   type Ratio_Limits (Has_High : Boolean := False) is record
      Low : Real;
      case Has_High is
         when True =>
            High : Real;

         when False =>
            null;
      end case;
   end record;
   type Ratio_Result (Success : Boolean := False) is record
      case Success is
         when True =>
            Value : Ratio_Limits;

         when False =>
            Fault : Error;
      end case;
   end record;
   --  Ends of an interval of a hardness ratio; -1 <= Low <= High <= 1.
   type Hardness_Interval is record
      Low  : Real;
      High : Real;
   end record;
   type Hardness_Result (Success : Boolean := False) is record
      case Success is
         when True =>
            Value : Hardness_Interval;

         when False =>
            Fault : Error;
      end case;
   end record;
   --  Limits of r = (A / Exposure_A) / (B / Exposure_B) for two Poisson
   --  counts at the central level Cl. No unit; the background is not
   --  subtracted. Invalid_Input: exposure_a and exposure_b finite above 0,
   --  a and b at most 1e6 and not both 0, cl in (0, 1), then the prior.
   --  No_Value: a bound below the smallest normal number.
   function Count_Ratio_Interval
     (A, B                   : Natural;
      Exposure_A, Exposure_B : Real;
      Cl                     : Real;
      Method                 : Ratio_Method) return Ratio_Result;
   --  Limits of (Rh - Rs) / (Rh + Rs) for a hard and a soft count, inside
   --  [-1, 1]. An absent upper limit of the ratio gives the upper limit 1.
   --  Errors as Count_Ratio_Interval, with exposure_hard and exposure_soft.
   function Hardness_Ratio_Interval
     (Hard, Soft                   : Natural;
      Exposure_Hard, Exposure_Soft : Real;
      Cl                           : Real;
      Method                       : Ratio_Method) return Hardness_Result;
end Ricemath_Phys_Stats.Count_Ratio;
