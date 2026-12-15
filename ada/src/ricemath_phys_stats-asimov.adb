with Ricemath_Phys_Stats.Float_Ops;
--  SPARK_Mode is Off: IEEE float arithmetic includes nonfinite values.

package body Ricemath_Phys_Stats.Asimov
  with SPARK_Mode => Off
is
   package Ops is new Ricemath_Phys_Stats.Float_Ops (Real);
   function Check_Input
     (Name : String; X : Real; Positive_Only : Boolean := False) return Result
   is
   begin
      if not Ops.Is_Finite (X) then
         return (False, Invalid (Name, "must be finite"));
      elsif Positive_Only and then X <= 0.0 then
         return (False, Invalid (Name, "must be above 0"));
      elsif X < 0.0 then
         return (False, Invalid (Name, "must be at least 0"));
      end if;
      return (True, X);
   end Check_Input;
   function Finite_Or (X : Real; Reason : String) return Result is
   begin
      if Ops.Is_Finite (X) then
         return (True, X);
      end if;
      return (False, No_Value_Error (Reason));
   end Finite_Or;
   --  ln(1+x)-x, with a series to avoid cancellation for small x.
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
   --  (1+x)*ln(1+x)-x, stable for small x.
   function H (X : Real) return Real is
   begin
      if X <= -1.0 then
         return 1.0;
      elsif abs X <= 0.5 then
         return X * X + (1.0 + X) * G (X);
      end if;
      return (1.0 + X) * Ops.Ln1p (X) - X;
   end H;
   --  Share input checks and ratio validation for the known-background forms.
   function Known_Z (S, B : Real; Exclusion : Boolean) return Result is
      R : Result := Check_Input ("s", S);
      Q : Real;
   begin
      if not R.Success then
         return R;
      end if;
      R := Check_Input ("b", B, Positive_Only => True);
      if not R.Success then
         return R;
      end if;
      R := Finite_Or (S / B, "s / b is not finite");
      if not R.Success then
         return R;
      end if;
      Q :=
        (if Exclusion
         then -(2.0 * (B * G (R.Value)))
         else 2.0 * (B * H (R.Value)));
      return Finite_Or (Ops.Sqrt (Q), "the significance is not finite");
   end Known_Z;
   function Asimov_Discovery_Z (S, B : Real) return Result
   is (Known_Z (S, B, Exclusion => False));
   function Asimov_Discovery_Z_Unc (S, B, Sigma_B : Real) return Result is
      R                                     : Result := Check_Input ("s", S);
      S2, Sb, D, A, C, Bb, Cc, Hh, Lead, Q2 : Real;
   begin
      if not R.Success then
         return R;
      end if;
      R := Check_Input ("b", B, Positive_Only => True);
      if not R.Success then
         return R;
      end if;
      R := Check_Input ("sigma_b", Sigma_B);
      if not R.Success then
         return R;
      end if;
      S2 := Sigma_B * Sigma_B;
      if S2 <= 0.0 then
         return Asimov_Discovery_Z (S, B);
      end if;
      Sb := S + B;
      D := B * B + Sb * S2;
      A := (S * B) / D;
      C := B + S2;
      Bb := (S2 * S) / (B * C);
      Cc := (B * B) / S2;
      if S <= 0.5 * B then
         Hh := S * B;
         Lead := (Hh * Hh) / (D * C);
         Q2 := (Lead + Sb * G (A)) - Cc * G (Bb);
      else
         Q2 := Sb * Ops.Ln1p (A) - Cc * Ops.Ln1p (Bb);
      end if;
      --  Rust max replaces NaN with the other operand, here zero.
      if Ops.Is_NaN (Q2) or else Q2 < 0.0 then
         Q2 := 0.0;
      end if;
      return Finite_Or (Ops.Sqrt (2.0 * Q2), "the significance is not finite");
   end Asimov_Discovery_Z_Unc;
   function Asimov_Exclusion_Z (S, B : Real) return Result
   is (Known_Z (S, B, Exclusion => True));
end Ricemath_Phys_Stats.Asimov;
