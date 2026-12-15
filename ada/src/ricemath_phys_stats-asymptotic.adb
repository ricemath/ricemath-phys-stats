with Ricemath_Phys_Stats.Float_Ops;
--  SPARK_Mode is Off: IEEE arithmetic includes nonfinite values.

package body Ricemath_Phys_Stats.Asymptotic
  with SPARK_Mode => Off
is
   package Ops is new Ricemath_Phys_Stats.Float_Ops (Real);
   function Check
     (Name : String; X : Real; Positive : Boolean := False) return Result is
   begin
      if not Ops.Is_Finite (X) then
         return (False, Invalid (Name, "must be finite"));
      elsif Positive and then X <= 0.0 then
         return (False, Invalid (Name, "must be above 0"));
      elsif X < 0.0 then
         return (False, Invalid (Name, "must be at least 0"));
      end if;
      return (True, X);
   end Check;
   function Finite_Or (X : Real; Reason : String) return Result
   is (if Ops.Is_Finite (X)
       then (True, X)
       else (False, No_Value_Error (Reason)));
   function P_Value_From_Q (Q : Real) return Pair_Result is
      R : constant Result := Check ("q", Q);
      Z : Real;
   begin
      if not R.Success then
         return (False, R.Fault);
      end if;
      Z := Ops.Sqrt (Q);
      return (True, Gaussian.Normal_Sf (Z).Value, Z);
   end P_Value_From_Q;
   function P_Value_Q_Tilde (Q, Mu_Over_Sigma : Real) return Pair_Result is
      R         : Result := Check ("q", Q);
      Square, Z : Real;
   begin
      if not R.Success then
         return (False, R.Fault);
      end if;
      R := Check ("mu_over_sigma", Mu_Over_Sigma, Positive => True);
      if not R.Success then
         return (False, R.Fault);
      end if;
      Square := Mu_Over_Sigma * Mu_Over_Sigma;
      Z :=
        (if Q <= Square
         then Ops.Sqrt (Q)
         else (Q + Square) / (2.0 * Mu_Over_Sigma));
      if not Ops.Is_Finite (Z) then
         return
           (False,
            No_Value_Error
              ("the boundary-adjusted significance is not finite"));
      end if;
      return (True, Gaussian.Normal_Sf (Z).Value, Z);
   end P_Value_Q_Tilde;
   function Cls_From_Q (Q, Q_Asimov : Real) return Result is
      R                         : Result := Check ("q", Q);
      A, Numerator, Denominator : Real;
   begin
      if not R.Success then
         return R;
      end if;
      R := Check ("q_asimov", Q_Asimov);
      if not R.Success then
         return R;
      end if;
      A := Ops.Sqrt (Q);
      Numerator := Gaussian.Normal_Sf (A).Value;
      Denominator := Gaussian.Normal_Cdf (Ops.Sqrt (Q_Asimov) - A).Value;
      if Denominator < Real'Model_Small then
         return
           (False,
            No_Value_Error
              ("the CLs denominator is below the smallest normal value"));
      end if;
      return
        Finite_Or (Numerator / Denominator, "the CLs ratio is not finite");
   end Cls_From_Q;
   function Expected_Cls_Limit (Sigma, Cl, N_Sigma : Real) return Result is
      R        : Result := Check ("sigma", Sigma, Positive => True);
      Alpha, P : Real;
   begin
      if not R.Success then
         return R;
      end if;
      if not Ops.Is_Finite (Cl) then
         return (False, Invalid ("cl", "must be finite"));
      elsif Cl <= 0.0 or else Cl >= 1.0 then
         return (False, Invalid ("cl", "must be above 0 and below 1"));
      elsif not Ops.Is_Finite (N_Sigma) then
         return (False, Invalid ("n_sigma", "must be finite"));
      end if;
      Alpha := 1.0 - Cl;
      P := Alpha * Gaussian.Normal_Cdf (N_Sigma).Value;
      if P < Real'Model_Small or else P >= 1.0 then
         return
           (False,
            No_Value_Error
              ("the expected-limit p-value is outside the normal range"));
      end if;
      R := Gaussian.Z_From_P (P);
      if not R.Success then
         return R;
      end if;
      return
        Finite_Or
          (Sigma * (R.Value + N_Sigma), "the expected limit is not finite");
   end Expected_Cls_Limit;
end Ricemath_Phys_Stats.Asymptotic;
