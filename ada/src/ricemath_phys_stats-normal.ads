--  Standard Gaussian probabilities and one-sided significances.
--  SPARK_Mode is Off: IEEE arithmetic includes nonfinite values.

generic
   type Real is digits <>;
package Ricemath_Phys_Stats.Normal with SPARK_Mode => Off, Pure is
   type Result (Success : Boolean := False) is record
      case Success is
         when True =>
            Value : Real;

         when False =>
            Fault : Error;
      end case;
   end record;
   --  Q(z) = erfc(z/sqrt(2))/2. Z is in standard deviations; Q is unitless.
   --  Invalid_Input names z for NaN. Infinities give zero or one.
   function Normal_Sf (Z : Real) return Result;
   --  Phi(z) = erfc(-z/sqrt(2))/2. Units and errors are as for Normal_Sf.
   function Normal_Cdf (Z : Real) return Result;
   --  Z = Phi^-1(1-p), in standard deviations, for unitless probability P.
   --  Invalid_Input names p unless finite, >= Model_Small and < 1.
   function Z_From_P (P : Real) return Result;
end Ricemath_Phys_Stats.Normal;
