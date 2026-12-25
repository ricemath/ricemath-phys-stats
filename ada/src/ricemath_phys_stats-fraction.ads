with Ricemath_Phys_Stats.Beta;
--  SPARK_Mode is Off: IEEE arithmetic includes nonfinite values.

generic
   type Real is digits <>;
package Ricemath_Phys_Stats.Fraction with SPARK_Mode => Off, Pure is
   package Beta_Law is new Ricemath_Phys_Stats.Beta (Real);
   subtype Result is Beta_Law.Result;
   --  Ends of an interval of a fraction; 0 <= Low <= High <= 1.
   type Interval is record
      Low  : Real;
      High : Real;
   end record;
   type Interval_Result (Success : Boolean := False) is record
      case Success is
         when True =>
            Value : Interval;

         when False =>
            Fault : Error;
      end case;
   end record;
   --  Central credible interval of a fraction with K successes in N trials
   --  and the prior Beta(Prior_A, Prior_B). Cl is a level; no value has
   --  units. Invalid_Input: n in [1, 1e6], k <= n, cl in (0, 1), then
   --  prior_a and prior_b finite in (0, 1e6]. No_Value: a bound below the
   --  smallest normal number.
   function Fraction_Interval_Bayes
     (K, N : Natural; Cl, Prior_A, Prior_B : Real) return Interval_Result;
   --  Median of the posterior Beta(k+Prior_A, n-k+Prior_B). Errors as
   --  Fraction_Interval_Bayes without cl.
   function Fraction_Median_Bayes
     (K, N : Natural; Prior_A, Prior_B : Real) return Result;
   --  Interval of Clopper and Pearson at the central level Cl.
   --  Invalid_Input: n in [1, 1e6], k <= n, then cl in (0, 1).
   function Fraction_Interval_Exact
     (K, N : Natural; Cl : Real) return Interval_Result;
   --  Score interval of Wilson at the central level Cl. Errors as
   --  Fraction_Interval_Exact.
   function Fraction_Interval_Wilson
     (K, N : Natural; Cl : Real) return Interval_Result;
end Ricemath_Phys_Stats.Fraction;
