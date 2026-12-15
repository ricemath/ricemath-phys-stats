--  SPARK_Mode is Off: IEEE arithmetic includes nonfinite values.

generic
   type Real is digits <>;
package Ricemath_Phys_Stats.Onoff with SPARK_Mode => Off, Pure is
   type Result (Success : Boolean := False) is record
      case Success is
         when True =>
            Value : Real;

         when False =>
            Fault : Error;
      end case;
   end record;
   --  sign(d)*sqrt(2*(e_on*h(d/(alpha*N))+e_off*h(-d/N))),
   --  d=n_on-alpha*n_off, N=n_on+n_off, e_on=alpha*N/(1+alpha),
   --  e_off=N/(1+alpha), h(x)=(1+x)*ln(1+x)-x. Both counts zero give zero.
   --  Counts are events; alpha is dimensionless; Z is in standard deviations.
   --  Invalid_Input: n_on, n_off <= Max_Count, then finite alpha > 0.
   --  No_Value: the result is not finite.
   function Li_Ma_Z (N_On, N_Off : Natural; Alpha : Real) return Result;
   --  Nonnegative root of (1+tau)*b*b+((1+tau)*s-N)*b-n_off*s=0.
   --  S and B are event means; tau=1/alpha is dimensionless.
   --  Invalid_Input: counts <= Max_Count, finite tau > 0, finite s >= 0.
   --  Checks follow argument order. No_Value: the result is not finite.
   function Onoff_Profile_B
     (N_On, N_Off : Natural; Tau, S : Real) return Result;
   --  2*(e_on*h((n_on-e_on)/e_on)+e_off*h((n_off-e_off)/e_off)),
   --  e_on=s+b, e_off=tau*b, b=profile(s). A zero count contributes e.
   --  Q is dimensionless. Input errors match Onoff_Profile_B.
   --  No_Value: a positive count has a nonpositive mean, or a nonfinite result.
   function Onoff_Q (N_On, N_Off : Natural; Tau, S : Real) return Result;
end Ricemath_Phys_Stats.Onoff;
