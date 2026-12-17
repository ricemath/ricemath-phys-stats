with Ricemath_Phys_Stats.Normal;
--  SPARK_Mode is Off: IEEE arithmetic includes nonfinite values.

generic
   type Real is digits <>;
package Ricemath_Phys_Stats.Asymptotic with SPARK_Mode => Off, Pure is
   package Gaussian is new Ricemath_Phys_Stats.Normal (Real);
   subtype Result is Gaussian.Result;
   type Pair_Result (Success : Boolean := False) is record
      case Success is
         when True =>
            P, Z : Real;

         when False =>
            Fault : Error;
      end case;
   end record;
   --  P = Q(sqrt(q)), Z = sqrt(q). Q and P are unitless; Z is in sigmas.
   --  Invalid_Input checks finite Q >= 0. A tail may underflow to zero.
   function P_Value_From_Q (Q : Real) return Pair_Result;
   --  M = Mu_Over_Sigma: Z = sqrt(q) if q <= M*M, else (q+M*M)/(2*M).
   --  P = Q(Z); inputs and P are unitless; Z is in sigmas. Invalid_Input
   --  checks finite Q >= 0, then M > 0; No_Value reports nonfinite Z.
   function P_Value_Q_Tilde (Q, Mu_Over_Sigma : Real) return Pair_Result;
   --  Unitless CLs = Q(sqrt(q))/Phi(sqrt(q_asimov)-sqrt(q)). Invalid_Input
   --  checks finite Q >= 0, then Q_Asimov >= 0. No_Value: tiny denominator
   --  (below Model_Small) or nonfinite ratio.
   function Cls_From_Q (Q, Q_Asimov : Real) return Result;
   --  sigma*(Phi^-1(1-(1-cl)*Phi(n_sigma))+n_sigma), in units of Sigma.
   --  Invalid_Input checks finite Sigma > 0, unitless Cl in (0,1), then
   --  finite N_Sigma in sigmas. No_Value: invalid p-value or nonfinite limit.
   function Expected_Cls_Limit (Sigma, Cl, N_Sigma : Real) return Result;
end Ricemath_Phys_Stats.Asymptotic;
