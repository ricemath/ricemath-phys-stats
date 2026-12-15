with Ricemath_Phys_Stats.Poisson;
--  SPARK_Mode is Off: IEEE arithmetic includes nonfinite values.

generic
   type Real is digits <>;
package Ricemath_Phys_Stats.Fc_Poisson with SPARK_Mode => Off, Pure is
   package P is new Ricemath_Phys_Stats.Poisson (Real);
   subtype Wide_Count is P.Wide_Count;
   type Count_Pair is array (1 .. 2) of Wide_Count;
   type Acceptance_Result (Success : Boolean := False) is record
      case Success is
         when True =>
            Value : Count_Pair;

         when False =>
            Fault : Error;
      end case;
   end record;
   type Pair is array (1 .. 2) of Real;
   type Interval_Result (Success : Boolean := False) is record
      case Success is
         when True =>
            Value : Pair;

         when False =>
            Fault : Error;
      end case;
   end record;
   --  Feldman-Cousins acceptance interval [n_low, n_high] of a count for the
   --  signal mean Mu with background B, at level Cl. Counts rank by
   --  R(n)=P(n;mu+b)/P(n;max(n,b)); the interval grows from the best rank
   --  until its probability is at least Cl. Mu, B are in events; Cl has no
   --  units; the result holds counts. Invalid_Input in order: "mu" (finite,
   --  in [0, Max_Mean]), "b" (same), "mu" (mu+b same), "cl" (in (0, 1)).
   function Fc_Acceptance (Mu, B, Cl : Real) return Acceptance_Result;
   --  Feldman-Cousins interval [mu_lo, mu_hi] of the signal mean for N
   --  observed events on the grid k*Step, scanned up to Mu_Max. N is in
   --  events; B, Step, Mu_Max are in events; Cl has no units. The result is
   --  in events. Invalid_Input in order: "n", "b", "cl", "step" (above 0),
   --  "mu_max" (at least 0), "step" (mu_max/step above 1e6); a grid value
   --  outside the mean range gives "mu". No_Value: no grid value holds n, or
   --  the last grid value holds n.
   function Fc_Interval
     (N : Natural; B, Cl, Step, Mu_Max : Real) return Interval_Result;
end Ricemath_Phys_Stats.Fc_Poisson;
