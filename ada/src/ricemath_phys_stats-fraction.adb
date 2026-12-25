with Ricemath_Phys_Stats.Checks;
with Ricemath_Phys_Stats.Float_Ops;
with Ricemath_Phys_Stats.Normal;

package body Ricemath_Phys_Stats.Fraction
  with SPARK_Mode => Off
is
   package Ops is new Ricemath_Phys_Stats.Float_Ops (Real);
   package Chk is new Ricemath_Phys_Stats.Checks (Real);
   package Gaussian is new Ricemath_Phys_Stats.Normal (Real);
   Max_Prior : constant := 1_000_000;

   function Bad (E : Error) return Interval_Result is (False, E);

   --  Null when the fraction is valid, else the fault.
   function Check_Fraction (K, N : Natural) return Chk.Verdict
   is (if N > Max_Count
       then Chk.Check_Count ("n", N)
       elsif N = 0
       then (Ok => False, Fault => Invalid ("n", "must be at least 1"))
       elsif K > N
       then (Ok => False, Fault => Invalid ("k", "must be at most n"))
       else (Ok => True));

   function Check_Prior (Name : String; V : Real) return Chk.Verdict is
      Vd : constant Chk.Verdict := Chk.Check_Positive (Name, V);
   begin
      if not Vd.Ok then
         return Vd;
      elsif V > Real (Max_Prior) then
         return (Ok => False, Fault => Invalid (Name, "must be at most 1e6"));
      end if;
      return Vd;
   end Check_Prior;

   function Order (Low, High : Real) return Interval is
      Lo : constant Real := Real'Min (Real'Max (Low, 0.0), 1.0);
      Hi : constant Real := Real'Min (Real'Max (High, 0.0), 1.0);
   begin
      return (if Lo <= Hi then (Lo, Hi) else (Hi, Hi));
   end Order;

   function Fraction_Interval_Bayes
     (K, N : Natural; Cl, Prior_A, Prior_B : Real) return Interval_Result
   is
      V     : Chk.Verdict := Check_Fraction (K, N);
      Alpha : Real;
      A, B  : Real;
      Lo    : Beta_Law.Result;
      Hi    : Beta_Law.Result;
   begin
      if V.Ok then
         V := Chk.Check_Level ("cl", Cl);
      end if;
      if V.Ok then
         V := Check_Prior ("prior_a", Prior_A);
      end if;
      if V.Ok then
         V := Check_Prior ("prior_b", Prior_B);
      end if;
      if not V.Ok then
         return Bad (V.Fault);
      end if;
      Alpha := 1.0 - Cl;
      A := Real (K) + Prior_A;
      B := Real (N - K) + Prior_B;
      Lo := Beta_Law.Quantile_Unchecked (Alpha / 2.0, A, B);
      if not Lo.Success then
         return Bad (Lo.Fault);
      end if;
      Hi := Beta_Law.Quantile_Unchecked (1.0 - Alpha / 2.0, A, B);
      if not Hi.Success then
         return Bad (Hi.Fault);
      end if;
      return (True, Order (Lo.Value, Hi.Value));
   end Fraction_Interval_Bayes;

   function Fraction_Median_Bayes
     (K, N : Natural; Prior_A, Prior_B : Real) return Result
   is
      V : Chk.Verdict := Check_Fraction (K, N);
   begin
      if V.Ok then
         V := Check_Prior ("prior_a", Prior_A);
      end if;
      if V.Ok then
         V := Check_Prior ("prior_b", Prior_B);
      end if;
      if not V.Ok then
         return (False, V.Fault);
      end if;
      return
        Beta_Law.Quantile_Unchecked
          (0.5, Real (K) + Prior_A, Real (N - K) + Prior_B);
   end Fraction_Median_Bayes;

   function Fraction_Interval_Exact
     (K, N : Natural; Cl : Real) return Interval_Result
   is
      V          : Chk.Verdict := Check_Fraction (K, N);
      Half       : Real;
      Xn, Xk     : Real;
      Low, High  : Real;
      Rl, Rh     : Beta_Law.Result;
   begin
      if V.Ok then
         V := Chk.Check_Level ("cl", Cl);
      end if;
      if not V.Ok then
         return Bad (V.Fault);
      end if;
      Half := (1.0 - Cl) / 2.0;
      Xn := Real (N);
      Xk := Real (K);
      if K = 0 then
         Low := 0.0;
      elsif K = N then
         Low := Ops.Exp (Ops.Ln (Half) / Xn);
      else
         Rl := Beta_Law.Quantile_Unchecked (Half, Xk, Xn - Xk + 1.0);
         if not Rl.Success then
            return Bad (Rl.Fault);
         end if;
         Low := Rl.Value;
      end if;
      if K = N then
         High := 1.0;
      elsif K = 0 then
         High := -Ops.Expm1 (Ops.Ln (Half) / Xn);
      else
         Rh := Beta_Law.Quantile_Unchecked (1.0 - Half, Xk + 1.0, Xn - Xk);
         if not Rh.Success then
            return Bad (Rh.Fault);
         end if;
         High := Rh.Value;
      end if;
      return (True, Order (Low, High));
   end Fraction_Interval_Exact;

   function Fraction_Interval_Wilson
     (K, N : Natural; Cl : Real) return Interval_Result
   is
      V              : Chk.Verdict := Check_Fraction (K, N);
      Zr             : Gaussian.Result;
      Z, Z2, Xn, Xk  : Real;
      Disc, Den      : Real;
      Low, High      : Real;
   begin
      if V.Ok then
         V := Chk.Check_Level ("cl", Cl);
      end if;
      if not V.Ok then
         return Bad (V.Fault);
      end if;
      Zr := Gaussian.Z_From_P ((1.0 - Cl) / 2.0);
      if not Zr.Success then
         return Bad (Zr.Fault);
      end if;
      Z := Zr.Value;
      Z2 := Z * Z;
      Xn := Real (N);
      Xk := Real (K);
      Disc := (Xk * (Xn - Xk)) / Xn + Z2 / 4.0;
      Den := Xn + Z2;
      High :=
        (if K = N
         then 1.0
         else ((Xk + Z2 / 2.0) + Z * Ops.Sqrt (Disc)) / Den);
      Low := (if K = 0 then 0.0 else (Xk * Xk) / ((Xn * Den) * High));
      return (True, Order (Low, High));
   end Fraction_Interval_Wilson;
end Ricemath_Phys_Stats.Fraction;
