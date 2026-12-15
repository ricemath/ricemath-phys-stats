with Ricemath_Phys_Stats.Poisson;
--  SPARK_Mode is Off: IEEE arithmetic includes nonfinite values.

generic
   type Real is digits <>;
package Ricemath_Phys_Stats.Limits with SPARK_Mode => Off, Pure is
   package P is new Ricemath_Phys_Stats.Poisson (Real);
   subtype Result is P.Result;
   type Pair is array (1 .. 2) of Real;
   type Pair_Result (Success : Boolean := False) is record
      case Success is
         when True =>
            Value : Pair;

         when False =>
            Fault : Error;
      end case;
   end record;
   --  Classical upper limit mu_up with P(N<=n; mu_up) = 1 - cl. N is events,
   --  Cl has no units, the result is in events. Invalid_Input: "n" above
   --  Max_Count, then "cl" not finite or outside (0, 1). No_Value: the root
   --  search meets a NaN probability or finds no finite upper bracket.
   function Upper_Limit (N : Natural; Cl : Real) return Result;
   --  Classical lower limit mu_lo with P(N>=n; mu_lo) = 1 - cl; 0 for n=0.
   --  Units and errors as Upper_Limit.
   function Lower_Limit (N : Natural; Cl : Real) return Result;
   --  Central interval [mu_lo, mu_up] with (1 - cl)/2 on each side
   --  (Garwood). Units and errors as Upper_Limit.
   function Central_Interval (N : Natural; Cl : Real) return Pair_Result;
end Ricemath_Phys_Stats.Limits;
