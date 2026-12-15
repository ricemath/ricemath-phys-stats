with Ricemath_Phys_Stats.Float_Ops;
--  SPARK_Mode is Off: IEEE arithmetic includes nonfinite values.

package body Ricemath_Phys_Stats.Normal
  with SPARK_Mode => Off
is
   package Ops is new Ricemath_Phys_Stats.Float_Ops (Real);
   Inv_Sqrt_Two_64 : constant Long_Float := 0.70710678118654752440;
   Tau_64          : constant Long_Float := 6.28318530717958647692;
   Inv_Sqrt_Pi_64  : constant Long_Float := 0.56418958354775628695;
   --  Preserve subnormal exponentials needed by the first Newton step.
   function Tail_Exp (X : Real) return Real is
      Half : constant Real := Ops.Exp (X * 0.5);
   begin
      return (if X < Ops.Ln (Real'Model_Small) then Half * Half
              else Ops.Exp (X));
   end Tail_Exp;
   --  erfc(x) = Gamma(1/2,x*x)/sqrt(pi) for x >= 0.
   --  Below one, integrate exp(-t*t) by its convergent power series.
   --  Above one, use the upper incomplete gamma continued fraction:
   --  b_n = x*x+1/2+2*n, a_n = -n*(n-1/2).
   --  Modified Lentz iteration avoids large numerator/denominator pairs.
   function Erfc_Positive (X : Real) return Real is
      Y, Term, Sum, B, C, D, H, An, Delta_H : Real;
      Tiny                                  : constant Real :=
        Real'Model_Small / Real'Model_Epsilon;
   begin
      if X > 28.0 then
         return 0.0;
      end if;
      Y := X * X;
      if X < 1.0 then
         Term := X;
         Sum := Term;
         for K in 1 .. 100 loop
            Term := Term * (-Y) / Real (K);
            Sum := Sum + Term / Real (2 * K + 1);
            exit when abs Term <= abs Sum * Real'Model_Epsilon * 0.25;
         end loop;
         return 1.0 - (2.0 * Real (Inv_Sqrt_Pi_64)) * Sum;
      end if;
      B := Y + 0.5;
      C := 1.0 / Tiny;
      D := 1.0 / B;
      H := D;
      for K in 1 .. 1000 loop
         An := -Real (K) * (Real (K) - 0.5);
         B := B + 2.0;
         D := An * D + B;
         C := B + An / C;
         D := 1.0 / D;
         Delta_H := D * C;
         H := H * Delta_H;
         exit when abs (Delta_H - 1.0) <= Real'Model_Epsilon * 0.5;
      end loop;
      --  Retain the square residual in the exponential. It matters in a tail.
      declare
         Residual : constant Real :=
           Real (Long_Long_Float (X) * Long_Long_Float (X)
                 - Long_Long_Float (Y));
      begin
         return ((Tail_Exp (-Y) * (1.0 - Residual))
                 * X * Real (Inv_Sqrt_Pi_64)) * H;
      end;
   end Erfc_Positive;
   function Sf (Z : Real) return Real is
      X : constant Real := Z * Real (Inv_Sqrt_Two_64);
      E : constant Real := Erfc_Positive (abs X);
   begin
      return 0.5 * (if X < 0.0 then 2.0 - E else E);
   end Sf;
   function Normal_Sf (Z : Real) return Result is
   begin
      if Ops.Is_NaN (Z) then
         return (False, Invalid ("z", "must not be NaN"));
      end if;
      return (True, Sf (Z));
   end Normal_Sf;
   function Normal_Cdf (Z : Real) return Result is
   begin
      return Normal_Sf (-Z);
   end Normal_Cdf;
   function Z_From_P (P : Real) return Result is
      R, Lr, C, Z, Q, Phi, Next : Real;
      Negate                    : constant Boolean := P > 0.5;
   begin
      if not Ops.Is_Finite (P) then
         return (False, Invalid ("p", "must be finite"));
      elsif P <= 0.0 then
         return (False, Invalid ("p", "must be above 0"));
      elsif P < Real'Model_Small or else P >= 1.0 then
         return
           (False,
            Invalid
              ("p", "must be at least the smallest normal value and below 1"));
      end if;
      R := (if Negate then 1.0 - P else P);
      if R >= 0.5 then
         return (True, 0.0);
      end if;
      Lr := Ops.Ln (R);
      C := 1.0 / Ops.Sqrt (Real (Tau_64));
      Z := Ops.Sqrt (-(2.0 * Lr));
      for K in 1 .. 100 loop
         Q := Sf (Z);
         Phi := Tail_Exp (-((Z * Z) * 0.5)) * C;
         Next := Z + ((Ops.Ln (Q) - Lr) * Q) / Phi;
         exit when not (Next < Z);
         Z := Next;
      end loop;
      return (True, (if Negate then -Z else Z));
   end Z_From_P;
end Ricemath_Phys_Stats.Normal;
