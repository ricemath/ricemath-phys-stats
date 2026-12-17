with Ricemath_Phys_Stats.Normal;
--  SPARK_Mode is Off: IEEE arithmetic includes nonfinite values.

generic
   type Real is digits <>;
package Ricemath_Phys_Stats.Poisson with SPARK_Mode => Off, Pure is
   package Gaussian is new Ricemath_Phys_Stats.Normal (Real);
   subtype Result is Gaussian.Result;
   --  A count of events, wide enough for the Rust u32 range.
   subtype Wide_Count is Long_Long_Integer range 0 .. 2**32 - 1;
   --  p(n;mu)=exp(-(stirlerr(n)+bd0(n,mu)))/sqrt(2*pi*n); mu=0 gives 1
   --  for n=0 and 0 else; n=0 gives exp(-mu). N is events, Mu is the mean
   --  in events; the result has no units.
   --  Invalid_Input: n <= Max_Count, then finite mu in [0, Max_Mean].
   function Poisson_Pmf (N : Natural; Mu : Real) return Result;
   --  P(N<=n)=sum of p(k), k=0..n. The sum runs from the largest term;
   --  the other side is 1-upper tail. Units and errors as Poisson_Pmf.
   function Poisson_Cdf (N : Natural; Mu : Real) return Result;
   --  P(N>=n)=sum of p(k), k>=n; n=0 gives 1, mu=0 gives 0.
   --  Units and errors as Poisson_Pmf.
   function Poisson_Sf (N : Natural; Mu : Real) return Result;
   --  Internal parts, exposed for the ports of the Rust unit tests.
   --  Bd0(x,mu)=x*ln(x/mu)+mu-x in events, by series near x=mu.
   function Bd0 (X, Mu : Real) return Real;
   --  P(N<=n) and P(N>=n) without input checks, for the other packages.
   function Cdf (N : Wide_Count; Mu : Real) return Real;
   function Sf (N : Wide_Count; Mu : Real) return Real;
   --  Sum of p(k) for k=n down to 0; no checks.
   function Lower (N : Wide_Count; Mu : Real) return Real;
   --  Sum of p(k) for k=m up to the largest count; no checks.
   function Upper (M : Wide_Count; Mu : Real) return Real;
   --  p(n;mu) without input checks, for the other packages.
   function Pmf (N : Wide_Count; Mu : Real) return Real;
end Ricemath_Phys_Stats.Poisson;
