with Ricemath_Phys_Stats.Float_Ops;
--  SPARK_Mode is Off: IEEE arithmetic includes nonfinite values.

package body Ricemath_Phys_Stats.Onoff
  with SPARK_Mode => Off
is
   package Ops is new Ricemath_Phys_Stats.Float_Ops (Real);
   function Check
     (N_On, N_Off : Natural; Name : String; X : Real) return Result
   is (if N_On > Max_Count
       then (False, Invalid ("n_on", "must be at most MAX_COUNT"))
       elsif N_Off > Max_Count
       then (False, Invalid ("n_off", "must be at most MAX_COUNT"))
       elsif not Ops.Is_Finite (X)
       then (False, Invalid (Name, "must be finite"))
       elsif X <= 0.0
       then (False, Invalid (Name, "must be above 0"))
       else (True, X));
   function Finite (X : Real) return Result
   is (if Ops.Is_Finite (X)
       then (True, X)
       else (False, No_Value_Error ("the result is not finite")));
   function G (X : Real) return Real is
      Q, Pw, Sum, Term : Real;
   begin
      if abs X <= 0.5 then
         Q := -X;
         Pw := Q * Q;
         Sum := -(Pw / 2.0);
         for K in 3 .. 200 loop
            Pw := Pw * Q;
            Term := Pw / Real (K);
            Sum := Sum - Term;
            exit when abs Term <= abs Sum * Real'Model_Epsilon;
         end loop;
         return Sum;
      end if;
      return Ops.Ln1p (X) - X;
   end G;
   function H (X : Real) return Real
   is (if X <= -1.0
       then 1.0
       elsif abs X <= 0.5
       then X * X + (1.0 + X) * G (X)
       else (1.0 + X) * Ops.Ln1p (X) - X);
   function Li_Ma_Z (N_On, N_Off : Natural; Alpha : Real) return Result is
      R                                     : Result :=
        Check (N_On, N_Off, "alpha", Alpha);
      Xon, Xoff, Nn, D, Den, E_On, E_Off, T : Real;
   begin
      if not R.Success then
         return R;
      elsif N_On + N_Off = 0 then
         return (True, 0.0);
      end if;
      Xon := Real (N_On);
      Xoff := Real (N_Off);
      Nn := Xon + Xoff;
      D := Xon - Alpha * Xoff;
      Den := 1.0 + Alpha;
      E_On := (Alpha * Nn) / Den;
      E_Off := Nn / Den;
      T := E_On * H (D / (Alpha * Nn)) + E_Off * H (-D / Nn);
      R := Finite (Ops.Sqrt (2.0 * T));
      if R.Success and then D < 0.0 then
         return (True, -R.Value);
      end if;
      return R;
   end Li_Ma_Z;
   function Onoff_Profile_B
     (N_On, N_Off : Natural; Tau, S : Real) return Result
   is
      R                           : constant Result :=
        Check (N_On, N_Off, "tau", Tau);
      Xoff, Nn, U, Bq, Disc, Root : Real;
   begin
      if not R.Success then
         return R;
      elsif not Ops.Is_Finite (S) then
         return (False, Invalid ("s", "must be finite"));
      elsif S < 0.0 then
         return (False, Invalid ("s", "must be at least 0"));
      end if;
      Xoff := Real (N_Off);
      Nn := Real (N_On) + Xoff;
      U := 1.0 + Tau;
      Bq := U * S - Nn;
      Disc := Bq * Bq + ((4.0 * U) * Xoff) * S;
      Root := Ops.Sqrt (Disc);
      return
        Finite
          ((if Bq <= 0.0
            then (Root - Bq) / (2.0 * U)
            else ((2.0 * Xoff) * S) / (Bq + Root)));
   end Onoff_Profile_B;
   function Term (N : Natural; E : Real) return Result
   is (if N = 0
       then (True, E)
       elsif E <= 0.0
       then (False, No_Value_Error ("the expected count is not positive"))
       else (True, E * H ((Real (N) - E) / E)));
   function Onoff_Q (N_On, N_Off : Natural; Tau, S : Real) return Result is
      B      : constant Result := Onoff_Profile_B (N_On, N_Off, Tau, S);
      T1, T2 : Result;
   begin
      if not B.Success then
         return B;
      end if;
      T1 := Term (N_On, S + B.Value);
      if not T1.Success then
         return T1;
      end if;
      T2 := Term (N_Off, Tau * B.Value);
      if not T2.Success then
         return T2;
      end if;
      return Finite (2.0 * (T1.Value + T2.Value));
   end Onoff_Q;
end Ricemath_Phys_Stats.Onoff;
