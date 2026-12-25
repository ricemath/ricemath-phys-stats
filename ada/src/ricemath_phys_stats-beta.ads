--  SPARK_Mode is Off: IEEE arithmetic includes nonfinite values.

generic
   type Real is digits <>;
package Ricemath_Phys_Stats.Beta with SPARK_Mode => Off, Pure is
   type Result (Success : Boolean := False) is record
      case Success is
         when True =>
            Value : Real;

         when False =>
            Fault : Error;
      end case;
   end record;
   --  Regularized incomplete beta function I_x(a,b), the probability that
   --  a beta variable is at most x. No value has units.
   --  Invalid_Input: finite x in [0, 1], then finite a and b in (0, 2e6].
   --  No_Value: the continued fraction does not converge or is not finite.
   function Beta_Cdf (X, A, B : Real) return Result;
   --  Smallest x with Beta_Cdf(x,a,b) >= p, by bisection. P is a
   --  probability. Invalid_Input: p in (0, 1), then a and b as Beta_Cdf.
   --  No_Value: the result is below the smallest normal number.
   function Beta_Quantile (P, A, B : Real) return Result;
   --  The quantile without input checks, for the other packages.
   function Quantile_Unchecked (P, A, B : Real) return Result;
end Ricemath_Phys_Stats.Beta;
