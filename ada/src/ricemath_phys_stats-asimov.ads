--  Asimov significances for expected event counts.
--  SPARK_Mode is Off: IEEE float arithmetic includes nonfinite values.

generic
   type Real is digits <>;

package Ricemath_Phys_Stats.Asimov
  with SPARK_Mode => Off, Pure
is

   type Result (Success : Boolean := False) is record
      case Success is
         when True =>
            Value : Real;

         when False =>
            Fault : Error;
      end case;
   end record;

   --  Z0 = sqrt(2*b*h(s/b)), h(x) = (1+x)*ln(1+x)-x.
   --  S and B are event counts. The result is in Gaussian standard deviations.
   --  Invalid_Input checks finite S >= 0, then finite B > 0.
   --  No_Value reports a nonfinite S/B or significance.
   function Asimov_Discovery_Z (S, B : Real) return Result;

   --  Z0 = sqrt(2*((s+b)*ln(1+A)-C*ln(1+B1))), where
   --  D = b*b+(s+b)*sigma_b*sigma_b, A = s*b/D,
   --  B1 = sigma_b*sigma_b*s/(b*(b+sigma_b*sigma_b)),
   --  C = b*b/(sigma_b*sigma_b). A zero squared uncertainty uses Z0 above.
   --  Inputs are event counts; Sigma_B is an absolute uncertainty.
   --  The result is in Gaussian standard deviations.
   --  Invalid_Input checks finite S >= 0, B > 0, Sigma_B >= 0 in that order.
   --  No_Value reports a nonfinite ratio or significance.
   function Asimov_Discovery_Z_Unc (S, B, Sigma_B : Real) return Result;

   --  Z1 = sqrt(-2*b*g(s/b)), g(x) = ln(1+x)-x.
   --  S and B are event counts. The result is in Gaussian standard deviations.
   --  Invalid_Input checks finite S >= 0, then finite B > 0.
   --  No_Value reports a nonfinite S/B or significance.
   function Asimov_Exclusion_Z (S, B : Real) return Result;

end Ricemath_Phys_Stats.Asimov;
