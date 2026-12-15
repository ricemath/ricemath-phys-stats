with Ricemath_Phys_Stats.Float_Ops;
--  SPARK_Mode is Off: IEEE arithmetic includes nonfinite values.

package body Ricemath_Phys_Stats.Lee
  with SPARK_Mode => Off
is
   package Ops is new Ricemath_Phys_Stats.Float_Ops (Real);
   function Check (Name : String; X : Real) return Result
   is (if not Ops.Is_Finite (X)
       then (False, Invalid (Name, "must be finite"))
       elsif X < 0.0
       then (False, Invalid (Name, "must be at least 0"))
       else (True, X));
   function Global (Q, N_Ref, Q_Ref : Real; Local : out Real) return Result is
      R    : Result := Check ("q", Q);
      E, G : Real;
   begin
      Local := 0.0;
      if not R.Success then
         return R;
      end if;
      R := Check ("n_ref", N_Ref);
      if not R.Success then
         return R;
      end if;
      R := Check ("q_ref", Q_Ref);
      if not R.Success then
         return R;
      end if;
      Local := Gaussian.Normal_Sf (Ops.Sqrt (Q)).Value;
      E := (Q - Q_Ref) * 0.5;
      G := Local + N_Ref * Ops.Exp (-E);
      return
        (if Ops.Is_Finite (G)
         then (True, G)
         else (False, No_Value_Error ("global p-value is not finite")));
   end Global;
   function Gross_Vitells_P_Global (Q, N_Ref, Q_Ref : Real) return Result is
      Local : Real;
   begin
      return Global (Q, N_Ref, Q_Ref, Local);
   end Gross_Vitells_P_Global;
   function Trials_Factor (Q, N_Ref, Q_Ref : Real) return Result is
      Local, T : Real;
      R        : constant Result := Global (Q, N_Ref, Q_Ref, Local);
   begin
      if not R.Success then
         return R;
      elsif Local < Real'Model_Small then
         return (False, No_Value_Error ("local p-value underflows"));
      end if;
      T := R.Value / Local;
      return
        (if Ops.Is_Finite (T)
         then (True, T)
         else (False, No_Value_Error ("trials factor is not finite")));
   end Trials_Factor;
   function Sidak_P_Global (P_Local, Trials : Real) return Result is
   begin
      if not Ops.Is_Finite (P_Local)
        or else P_Local < 0.0
        or else P_Local > 1.0
      then
         return (False, Invalid ("p_local", "must be finite and in [0, 1]"));
      elsif not Ops.Is_Finite (Trials) or else Trials < 1.0 then
         return (False, Invalid ("trials", "must be finite and at least 1"));
      end if;
      return (True, -Ops.Expm1 (Trials * Ops.Ln1p (-P_Local)));
   end Sidak_P_Global;
end Ricemath_Phys_Stats.Lee;
