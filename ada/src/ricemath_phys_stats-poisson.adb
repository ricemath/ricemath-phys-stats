with Ricemath_Phys_Stats.Float_Ops;

package body Ricemath_Phys_Stats.Poisson
  with SPARK_Mode => Off
is
   package Ops is new Ricemath_Phys_Stats.Float_Ops (Real);
   Eps   : constant Real := Real'Model_Epsilon;
   Tau64 : constant Long_Float := 6.283185307179586;
   Tau   : constant Real := Real (Tau64);

   function Check (N : Natural; Mu : Real) return Result
   is (if N > Max_Count
       then (False, Invalid ("n", "must be at most 1e6"))
       elsif not Ops.Is_Finite (Mu)
       then (False, Invalid ("mu", "must be finite"))
       elsif Mu < 0.0
       then (False, Invalid ("mu", "must be at least 0"))
       elsif Mu > Real (Max_Mean)
       then (False, Invalid ("mu", "must be at most 1e7"))
       else (True, Mu));

   --  ln n! - (n+1/2) ln n + n - ln sqrt(2 pi), for n >= 1. For n <= 15
   --  ln n! is the log of the exact product (no gamma function is ported).
   function Stirlerr (N : Wide_Count) return Real is
      X : constant Real := Real (N);
      F : Real := 1.0;
   begin
      if N <= 15 then
         for K in 2 .. N loop
            F := F * Real (K);
         end loop;
         return
           ((Ops.Ln (F) - (X + 0.5) * Ops.Ln (X)) + X)
           - 0.5 * Ops.Ln (Tau);
      end if;
      declare
         S0 : constant Real := 1.0 / 12.0;
         S1 : constant Real := 1.0 / 360.0;
         S2 : constant Real := 1.0 / 1260.0;
         S3 : constant Real := 1.0 / 1680.0;
         S4 : constant Real := 1.0 / 1188.0;
         X2 : constant Real := X * X;
      begin
         return (S0 - (S1 - (S2 - (S3 - S4 / X2) / X2) / X2) / X2) / X;
      end;
   end Stirlerr;

   function Bd0 (X, Mu : Real) return Real is
      D   : constant Real := X - Mu;
      Sum : constant Real := X + Mu;
   begin
      if abs D < Sum / 10.0 then
         declare
            V  : constant Real := D / Sum;
            S  : Real := D * V;
            Ej : Real := (2.0 * X) * V;
            V2 : constant Real := V * V;
            T  : Real;
         begin
            for J in 1 .. 1000 loop
               Ej := Ej * V2;
               T := Ej / Real (2 * J + 1);
               S := S + T;
               exit when abs T <= abs S * Eps;
            end loop;
            return S;
         end;
      end if;
      return (X * Ops.Ln (X / Mu) + Mu) - X;
   end Bd0;

   function Pmf (N : Wide_Count; Mu : Real) return Real is
      X : constant Real := Real (N);
   begin
      if Mu <= 0.0 then
         return (if N = 0 then 1.0 else 0.0);
      elsif N = 0 then
         return Ops.Exp (-Mu);
      end if;
      return Ops.Exp (-(Stirlerr (N) + Bd0 (X, Mu))) / Ops.Sqrt (Tau * X);
   end Pmf;

   function Lower (N : Wide_Count; Mu : Real) return Real is
      T : Real := Pmf (N, Mu);
      S : Real := T;
      K : Wide_Count := N;
   begin
      while K > 0 loop
         T := (T * Real (K)) / Mu;
         S := S + T;
         exit when T <= S * Eps;
         K := K - 1;
      end loop;
      return S;
   end Lower;

   function Upper (M : Wide_Count; Mu : Real) return Real is
      T : Real := Pmf (M, Mu);
      S : Real := T;
      K : Wide_Count := M;
   begin
      while K < Wide_Count'Last loop
         K := K + 1;
         T := (T * Mu) / Real (K);
         S := S + T;
         exit when T <= S * Eps;
      end loop;
      return S;
   end Upper;

   function Cdf (N : Wide_Count; Mu : Real) return Real
   is (if Mu <= 0.0
       then 1.0
       elsif Real (N) < Mu
       then Lower (N, Mu)
       else 1.0 - Upper (N + 1, Mu));

   function Sf (N : Wide_Count; Mu : Real) return Real
   is (if N = 0
       then 1.0
       elsif Mu <= 0.0
       then 0.0
       elsif Real (N) > Mu
       then Upper (N, Mu)
       else 1.0 - Lower (N - 1, Mu));

   function Poisson_Pmf (N : Natural; Mu : Real) return Result is
      R : constant Result := Check (N, Mu);
   begin
      return (if R.Success then (True, Pmf (Wide_Count (N), Mu)) else R);
   end Poisson_Pmf;

   function Poisson_Cdf (N : Natural; Mu : Real) return Result is
      R : constant Result := Check (N, Mu);
   begin
      return (if R.Success then (True, Cdf (Wide_Count (N), Mu)) else R);
   end Poisson_Cdf;

   function Poisson_Sf (N : Natural; Mu : Real) return Result is
      R : constant Result := Check (N, Mu);
   begin
      return (if R.Success then (True, Sf (Wide_Count (N), Mu)) else R);
   end Poisson_Sf;
end Ricemath_Phys_Stats.Poisson;
