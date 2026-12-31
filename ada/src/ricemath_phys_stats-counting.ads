with Ricemath_Phys_Stats.Poisson;
--  SPARK_Mode is Off: IEEE arithmetic includes nonfinite values.

generic
   type Real is digits <>;
package Ricemath_Phys_Stats.Counting with SPARK_Mode => Off, Pure is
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
   type Triple is array (1 .. 3) of Real;
   type Triple_Result (Success : Boolean := False) is record
      case Success is
         when True =>
            Value : Triple;

         when False =>
            Fault : Error;
      end case;
   end record;
   type Count_Result (Success : Boolean := False) is record
      case Success is
         when True =>
            Value : Natural;

         when False =>
            Fault : Error;
      end case;
   end record;
   --  [p, Z] with p = P(N>=n; b) and Z = Phi^-1(1-p). N is events, B is the
   --  background mean in events; p has no units, Z is in standard deviations.
   --  Invalid_Input: n in 1 .. Max_Count, then finite b in (0, Max_Mean].
   --  No_Value: p below the smallest normal value or not below 1.
   function Discovery_P_Value (N : Natural; B : Real) return Pair_Result;
   --  Z = sign(n-b) sqrt(2 b h((n-b)/b)), h(x)=(1+x)ln(1+x)-x; n=0 gives
   --  -sqrt(2 b). N is events, B is in events, Z is in standard deviations.
   --  Invalid_Input: n <= Max_Count, then b in (0, Max_Mean].
   --  No_Value: (n-b)/b or Z is not finite.
   function Lr_Discovery_Z (N : Natural; B : Real) return Result;
   --  The smallest count n with P(N>=n; b) <= Q(z), found by doubling and
   --  bisection. B is in events, Z in standard deviations, the result in
   --  events. Invalid_Input: finite b in (0, Max_Mean], then finite z > 0.
   --  No_Value: the count passes Max_Count.
   function Discovery_Count (B, Z : Real) return Count_Result;
   --  [CLs+b, CLb, CLs] for a count N, a signal S and a background B, all
   --  in events: CLs+b = P(N<=n; s+b), CLb = P(N<=n; b), CLs = CLs+b / CLb.
   --  The values have no units. Invalid_Input: n <= Max_Count, then finite
   --  s >= 0, then b in [0, Max_Mean], then s+b in [0, Max_Mean] (named s).
   --  No_Value: CLb is below the smallest normal value.
   function Cls_Values (N : Natural; S, B : Real) return Triple_Result;
   type Bands is array (1 .. 5) of Real;
   type Bands_Result (Success : Boolean := False) is record
      case Success is
         when True =>
            Value : Bands;

         when False =>
            Fault : Error;
      end case;
   end record;
   --  Signal limit solving CDF(n, s+b) / CDF(n, b) = 1-cl, in events.
   --  Invalid_Input: n > Max_Count, b outside [0, Max_Mean], or cl outside
   --  (0, 1), checked in that order. No_Value: background CDF underflow or
   --  no finite root bracket.
   function Cls_Upper_Limit (N : Natural; B, Cl : Real) return Result;
   --  Limits at background Poisson quantiles Phi(-2), Phi(-1), 1/2,
   --  Phi(1), Phi(2), in events. Invalid_Input: b outside (0, Max_Mean]
   --  or cl outside (0, 1). No_Value: quantile above Max_Count or root error.
   function Cls_Expected_Limits (B, Cl : Real) return Bands_Result;
end Ricemath_Phys_Stats.Counting;
