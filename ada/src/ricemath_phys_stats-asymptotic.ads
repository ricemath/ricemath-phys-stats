with Ricemath_Phys_Stats.Normal;
--  Profile likelihood laws for one parameter in the large-sample limit.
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
   --  With M = Mu_Over_Sigma, Z = sqrt(q) for q <= M*M, else
   --  Z = (q+M*M)/(2*M); P = Q(Z). Inputs and P are unitless; Z is in sigmas.
   --  Invalid_Input checks finite Q >= 0, then finite Mu_Over_Sigma > 0.
   --  No_Value reports a nonfinite Z.
   function P_Value_Q_Tilde (Q, Mu_Over_Sigma : Real) return Pair_Result;
   --  CLs = Q(sqrt(q))/Phi(sqrt(q_asimov)-sqrt(q)), a unitless ratio.
   --  Invalid_Input checks finite Q >= 0, then finite Q_Asimov >= 0.
   --  No_Value reports a denominator below Model_Small or a nonfinite ratio.
   function Cls_From_Q (Q, Q_Asimov : Real) return Result;
   --  sigma*(Phi^-1(1-(1-cl)*Phi(n_sigma))+n_sigma), in units of Sigma.
   --  Cl is unitless; N_Sigma is in Gaussian standard deviations.
   --  Invalid_Input checks finite Sigma > 0, Cl in (0,1), then N_Sigma.
   --  No_Value reports a p-value outside the normal range or a nonfinite limit.
   function Expected_Cls_Limit (Sigma, Cl, N_Sigma : Real) return Result;
end Ricemath_Phys_Stats.Asymptotic;
