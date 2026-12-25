--  SPARK_Mode is Off: IEEE arithmetic includes nonfinite values.

generic
   type Real is digits <>;
package Ricemath_Phys_Stats.Z_Bi_Fc_Gauss with SPARK_Mode => Off, Pure is
   type Result (Success : Boolean := False) is record
      case Success is
         when True =>
            Value : Real;

         when False =>
            Fault : Error;
      end case;
   end record;
   type Pair is array (1 .. 2) of Real;
   type Pair_Result (Success : Boolean := False) is record
      case Success is
         when True =>
            Value : Pair;

         when False =>
            Fault : Error;
      end case;
   end record;
   --  Exact binomial p-value I_rho(n_on, 1+n_off), rho=1/(1+tau), of n_on
   --  counts in the source region and n_off in the background region. tau is
   --  the exposure ratio of the off region to the on region (no units).
   --  n_on=0 gives 1. Invalid_Input in order: n_on, n_off <= Max_Count, then
   --  finite tau > 0.
   function Onoff_P_Bi (N_On, N_Off : Natural; Tau : Real) return Result;
   --  Z=sqrt(2)*erfinv(1-2p) of Onoff_P_Bi from the smaller tail, in
   --  standard deviations. Same checks. No_Value: n_on=0, or a tail below the
   --  smallest normal number.
   function Onoff_Z_Bi (N_On, N_Off : Natural; Tau : Real) return Result;
   --  Feldman-Cousins acceptance interval [x1, x2] of x ~ N(m, 1) at level
   --  Cl, for the true mean M >= 0, in standard deviations. The lower end is
   --  -Infinity for m=0 and cl >= 0.5. Invalid_Input in order: finite m,
   --  m >= 0, cl in (0, 1). No_Value: a level too close to 1 for the type.
   function Fc_Gauss_Acceptance (M, Cl : Real) return Pair_Result;
   --  Feldman-Cousins confidence interval [lo, hi] of the mean for one
   --  measurement X ~ N(m, 1), in standard deviations. Invalid_Input in
   --  order: finite x, cl in (0, 1). No_Value: x in no acceptance interval.
   function Fc_Gauss_Interval (X, Cl : Real) return Pair_Result;
   --  The same for standard deviation Sigma > 0; X, Sigma and the result
   --  share one unit. Invalid_Input in order: finite x, sigma > 0, cl in
   --  (0, 1). No_Value: a scaled end is not finite.
   function Fc_Gauss_Interval_Sigma (X, Sigma, Cl : Real) return Pair_Result;
end Ricemath_Phys_Stats.Z_Bi_Fc_Gauss;
