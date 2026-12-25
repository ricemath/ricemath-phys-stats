with Ricemath_Phys_Stats.Checks;
with Ricemath_Phys_Stats.Float_Ops;

package body Ricemath_Phys_Stats.Beta
  with SPARK_Mode => Off
is
   package Ops is new Ricemath_Phys_Stats.Float_Ops (Real);
   package Chk is new Ricemath_Phys_Stats.Checks (Real);
   Eps       : constant Real := Real'Model_Epsilon;
   Tau       : constant Real := Real (Long_Float'(6.283185307179586));
   Max_Shape : constant := 2_000_000;
   Max_Terms : constant := 100_000;

   function Shape (Name : String; V : Real) return Result is
      Vd : constant Chk.Verdict := Chk.Check_Positive (Name, V);
   begin
      if not Vd.Ok then
         return (False, Vd.Fault);
      elsif V > Real (Max_Shape) then
         return (False, Invalid (Name, "must be at most 2e6"));
      end if;
      return (True, V);
   end Shape;

   --  ln Gamma(z) - (z-1/2) ln z + z - ln sqrt(2 pi) for z > 0. Below 15
   --  the argument is raised by whole steps and ln Gamma follows from
   --  the recurrence ln Gamma(z) = ln Gamma(z+1) - ln z.
   function Series (Z : Real) return Real is
      Z2 : constant Real := Z * Z;
   begin
      return
        (1.0
         / 12.0
         - (1.0
            / 360.0
            - (1.0 / 1260.0 - (1.0 / 1680.0 - (1.0 / 1188.0) / Z2) / Z2) / Z2)
           / Z2)
        / Z;
   end Series;

   function Stirling_Remainder (Z : Real) return Real is
      Zs  : Real := Z;
      Sum : Real := 0.0;
   begin
      if Z >= 15.0 then
         return Series (Z);
      end if;
      while Zs < 15.0 loop
         Sum := Sum + Ops.Ln (Zs);
         Zs := Zs + 1.0;
      end loop;
      return
        ((Series (Zs) + ((Zs - 0.5) * Ops.Ln (Zs) - Zs)) - Sum)
        - ((Z - 0.5) * Ops.Ln (Z) - Z);
   end Stirling_Remainder;

   --  u ln(u/mu) + mu - u without cancellation near u = mu.
   function Bd0 (U, Mu : Real) return Real is
      D               : constant Real := U - Mu;
      Sum             : constant Real := U + Mu;
      V, S, Ej, V2, T : Real;
   begin
      if abs D < Sum / 10.0 then
         V := D / Sum;
         S := D * V;
         Ej := (2.0 * U) * V;
         V2 := V * V;
         for J in 1 .. 1000 loop
            Ej := Ej * V2;
            T := Ej / Real (2 * J + 1);
            S := S + T;
            exit when abs T <= abs S * Eps;
         end loop;
         return S;
      end if;
      return (U * Ops.Ln (U / Mu) + Mu) - U;
   end Bd0;

   --  x^a y^b / B(a,b) with y = 1 - x, for 0 < x < 1.
   function Density_Factor (X, Y, A, B : Real) return Real is
      Ab   : constant Real := A + B;
      Lead : constant Real := Ops.Sqrt ((A * B) / (Tau * Ab));
      Corr : constant Real :=
        (Stirling_Remainder (Ab) - Stirling_Remainder (A))
        - Stirling_Remainder (B);
      Dev  : constant Real := Bd0 (A, Ab * X) + Bd0 (B, Ab * Y);
   begin
      return Lead * Ops.Exp (Corr - Dev);
   end Density_Factor;

   --  1/(1+d_1/(1+d_2/...)) by the ratio form with a guard against a zero
   --  denominator.
   function Fraction_Tail (X, A, B : Real) return Result is
      Tiny      : constant Real := 1.0E-30;
      --  exact-ok: guard against a zero denominator, not a formula number
      F         : Real := Tiny;
      C         : Real := Tiny;
      Dd        : Real := 0.0;
      Num, Den  : Real;
      Xm, Ratio : Real;
      I         : Natural;
   begin
      for J in 1 .. Max_Terms loop
         if J = 1 then
            Num := 1.0;
         else
            I := J - 1;
            Xm := Real (I / 2);
            if I mod 2 = 1 then
               Den := (A + 2.0 * Xm) * (A + 2.0 * Xm + 1.0);
               Num := -(((A + Xm) * (A + B + Xm)) * X) / Den;
            else
               Den := (A + 2.0 * Xm - 1.0) * (A + 2.0 * Xm);
               Num := ((Xm * (B - Xm)) * X) / Den;
            end if;
         end if;
         Dd := 1.0 + Num * Dd;
         if abs Dd < Tiny then
            Dd := Tiny;
         end if;
         C := 1.0 + Num / C;
         if abs C < Tiny then
            C := Tiny;
         end if;
         Dd := 1.0 / Dd;
         Ratio := C * Dd;
         F := F * Ratio;
         if not Ops.Is_Finite (F) then
            return
              (False, No_Value_Error ("the continued fraction is not finite"));
         end if;
         if abs (Ratio - 1.0) <= Eps then
            return (True, F);
         end if;
      end loop;
      return
        (False, No_Value_Error ("the continued fraction did not converge"));
   end Fraction_Tail;

   function Direct (X, Y, A, B : Real) return Result is
      T : constant Result := Fraction_Tail (X, A, B);
   begin
      if not T.Success then
         return T;
      end if;
      return (True, (Density_Factor (X, Y, A, B) / A) * T.Value);
   end Direct;

   function Cdf_Unchecked (X, A, B : Real) return Result is
      Y : constant Real := 1.0 - X;
      R : Result;
      V : Real;
   begin
      if X <= 0.0 then
         return (True, 0.0);
      elsif X >= 1.0 then
         return (True, 1.0);
      end if;
      if X <= (A + 1.0) / (A + B + 2.0) then
         R := Direct (X, Y, A, B);
         if not R.Success then
            return R;
         end if;
         V := R.Value;
      else
         R := Direct (X => Y, Y => X, A => B, B => A);
         if not R.Success then
            return R;
         end if;
         V := 1.0 - R.Value;
      end if;
      return (True, Real'Min (Real'Max (V, 0.0), 1.0));
   end Cdf_Unchecked;

   function Beta_Cdf (X, A, B : Real) return Result is
      Ra : Result;
      Rb : Result;
   begin
      if not Ops.Is_Finite (X) then
         return (False, Invalid ("x", "must be finite"));
      elsif X < 0.0 or else X > 1.0 then
         return (False, Invalid ("x", "must be in [0, 1]"));
      end if;
      Ra := Shape ("a", A);
      if not Ra.Success then
         return Ra;
      end if;
      Rb := Shape ("b", B);
      if not Rb.Success then
         return Rb;
      end if;
      return Cdf_Unchecked (X, A, B);
   end Beta_Cdf;

   function Quantile_Unchecked (P, A, B : Real) return Result is
      Lo  : Real := Real'Model_Small;
      Hi  : Real := 1.0;
      Mid : Real;
      R   : Result := Cdf_Unchecked (Lo, A, B);
   begin
      if not R.Success then
         return R;
      elsif R.Value >= P then
         return
           (False,
            No_Value_Error
              ("the quantile is below the smallest normal number"));
      end if;
      loop
         Mid := Lo + (Hi - Lo) * 0.5;
         if Mid <= Lo or else Mid >= Hi then
            return (True, Hi);
         end if;
         R := Cdf_Unchecked (Mid, A, B);
         if not R.Success then
            return R;
         elsif R.Value >= P then
            Hi := Mid;
         else
            Lo := Mid;
         end if;
      end loop;
   end Quantile_Unchecked;

   function Beta_Quantile (P, A, B : Real) return Result is
      Vp : constant Chk.Verdict := Chk.Check_Level ("p", P);
      Ra : Result;
      Rb : Result;
   begin
      if not Vp.Ok then
         return (False, Vp.Fault);
      end if;
      Ra := Shape ("a", A);
      if not Ra.Success then
         return Ra;
      end if;
      Rb := Shape ("b", B);
      if not Rb.Success then
         return Rb;
      end if;
      return Quantile_Unchecked (P, A, B);
   end Beta_Quantile;
end Ricemath_Phys_Stats.Beta;
