with Ricemath_Phys_Stats.Poisson;
--  SPARK_Mode is Off: IEEE arithmetic includes nonfinite values.

generic
   type Real is digits <>;
package Ricemath_Phys_Stats.Cls with SPARK_Mode => Off, Pure is
   package P is new Ricemath_Phys_Stats.Poisson (Real);
   subtype Result is P.Result;
   type Triple is array (1 .. 3) of Real;
   type Quintuple is array (1 .. 5) of Real;
   type Triple_Result (Success : Boolean := False) is record
      case Success is
         when True =>
            Value : Triple;

         when False =>
            Fault : Error;
      end case;
   end record;
   type Quintuple_Result (Success : Boolean := False) is record
      case Success is
         when True =>
            Value : Quintuple;

         when False =>
            Fault : Error;
      end case;
   end record;
   --  [CLs+b, CLb, CLs] = [P(N<=n;s+b), P(N<=n;b), CLs+b/CLb]. N is events,
   --  S and B are mean events; the values have no units.
   --  Invalid_Input: n <= Max_Count, finite s >= 0, b in [0, Max_Mean],
   --  s+b in [0, Max_Mean] (named s), in this order.
   --  No_Value: CLb is below the smallest normal value.
   function Cls_Values (N : Natural; S, B : Real) return Triple_Result;
   --  The s_up with P(N<=n;s_up+b)/P(N<=n;b) = 1-cl. S_up is in mean events;
   --  cl has no units. Invalid_Input: n, then b, then cl in (0, 1).
   --  No_Value: CLb below the smallest normal value, NaN in the root
   --  search, or no finite upper end.
   function Cls_Upper_Limit (N : Natural; B, Cl : Real) return Result;
   --  Limits at the counts n_q, the smallest n with P(N<=n;b) >= q for
   --  q = Phi(-2), Phi(-1), 1/2, Phi(1), Phi(2); limit units are mean events.
   --  Invalid_Input: b in (0, Max_Mean], then cl in (0, 1). No_Value: n_q
   --  above Max_Count, or the errors of Cls_Upper_Limit.
   function Cls_Expected_Limits (B, Cl : Real) return Quintuple_Result;
end Ricemath_Phys_Stats.Cls;
