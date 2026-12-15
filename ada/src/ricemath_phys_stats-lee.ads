with Ricemath_Phys_Stats.Normal;
--  SPARK_Mode is Off: IEEE arithmetic includes nonfinite values.

generic
   type Real is digits <>;
package Ricemath_Phys_Stats.Lee with SPARK_Mode => Off, Pure is
   package Gaussian is new Ricemath_Phys_Stats.Normal (Real);
   subtype Result is Gaussian.Result;
   --  Q(sqrt(q))+n_ref*exp(-(q-q_ref)/2), dimensionless and not clipped.
   --  Invalid_Input: finite nonnegative q, n_ref, q_ref, in order.
   --  No_Value: the global bound is not finite.
   function Gross_Vitells_P_Global (Q, N_Ref, Q_Ref : Real) return Result;
   --  Global bound / Q(sqrt(q)), a dimensionless trials factor.
   --  Same input errors; No_Value: nonfinite bound or ratio, or local underflow.
   function Trials_Factor (Q, N_Ref, Q_Ref : Real) return Result;
   --  -expm1(trials*ln1p(-p_local)), a dimensionless probability.
   --  Invalid_Input: finite p_local in [0,1], then finite trials >= 1.
   function Sidak_P_Global (P_Local, Trials : Real) return Result;
end Ricemath_Phys_Stats.Lee;
