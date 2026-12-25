with Ricemath_Phys_Stats.Beta;
with Ricemath_Phys_Stats.Checks;
with Ricemath_Phys_Stats.Float_Ops;
with Ricemath_Phys_Stats.Normal;

package body Ricemath_Phys_Stats.Z_Bi_Fc_Gauss
  with SPARK_Mode => Off
is
   package Ops is new Ricemath_Phys_Stats.Float_Ops (Real);
   package C is new Ricemath_Phys_Stats.Checks (Real);
   package B is new Ricemath_Phys_Stats.Beta (Real);
   package N is new Ricemath_Phys_Stats.Normal (Real);

   Steps : constant := 400;

   function Fail (E : Error) return Result is (False, E);

   function Fail_Pair (E : Error) return Pair_Result is (False, E);

   function Sf (Z : Real) return Real
   is (if Ops.Is_NaN (Z) then Ops.Not_A_Number else N.Normal_Sf (Z).Value);

   function Verdict_Of
     (N_On, N_Off : Natural; Tau : Real) return C.Verdict is
   begin
      return V : C.Verdict := C.Check_Count ("n_on", N_On) do
         if V.Ok then
            V := C.Check_Count ("n_off", N_Off);
         end if;
         if V.Ok then
            V := C.Check_Positive ("tau", Tau);
         end if;
      end return;
   end Verdict_Of;

   function P_Unchecked (N_On, N_Off : Natural; Tau : Real) return Result is
   begin
      if N_On = 0 then
         return (True, 1.0);
      end if;
      declare
         R : constant B.Result :=
           B.Beta_Cdf (1.0 / (1.0 + Tau), Real (N_On), Real (N_Off + 1));
      begin
         return (if R.Success then (True, R.Value) else Fail (R.Fault));
      end;
   end P_Unchecked;

   function Onoff_P_Bi (N_On, N_Off : Natural; Tau : Real) return Result is
      V : constant C.Verdict := Verdict_Of (N_On, N_Off, Tau);
   begin
      return
        (if V.Ok then P_Unchecked (N_On, N_Off, Tau) else Fail (V.Fault));
   end Onoff_P_Bi;

   function Onoff_Z_Bi (N_On, N_Off : Natural; Tau : Real) return Result is
      V      : constant C.Verdict := Verdict_Of (N_On, N_Off, Tau);
      P      : Result;
      Tail   : Real;
      Negate : Boolean := False;
   begin
      if not V.Ok then
         return Fail (V.Fault);
      elsif N_On = 0 then
         return
           Fail
             (No_Value_Error
                ("n_on = 0 gives p = 1 and an infinite negative Z"));
      end if;
      P := P_Unchecked (N_On, N_Off, Tau);
      if not P.Success then
         return P;
      end if;
      Tail := P.Value;
      if P.Value > 0.5 then
         declare
            Q : constant B.Result :=
              B.Beta_Cdf
                (Tau / (1.0 + Tau), Real (N_Off + 1), Real (N_On));
         begin
            if not Q.Success then
               return Fail (Q.Fault);
            end if;
            Tail := Q.Value;
            Negate := True;
         end;
      end if;
      if Tail < Real'Model_Small then
         return
           Fail
             (No_Value_Error
                ("the smaller tail is below the smallest normal number"));
      end if;
      declare
         Z : constant N.Result := N.Z_From_P (Tail);
      begin
         if not Z.Success then
            return Fail (No_Value_Error ("no significance for this tail"));
         end if;
         return (True, (if Negate then -Z.Value else Z.Value));
      end;
   end Onoff_Z_Bi;

   function Half_Width (Cl : Real) return Result is
      Z : constant N.Result := N.Z_From_P ((1.0 - Cl) * 0.5);
   begin
      return
        (if Z.Success
         then (True, Z.Value)
         else
           Fail
             (No_Value_Error
                ("the level is too close to 1 for the type")));
   end Half_Width;

   function Tails (X1, M : Real) return Real
   is (Sf (Ops.Sqrt (M * M - 2.0 * X1 * M)) + Sf (M - X1));

   function X1_Below (M, Cl : Real) return Result is
      Target : constant Real := 1.0 - Cl;
      Hi     : Real := 0.0;
      Lo     : Real := -1.0;
      Mid    : Real;
   begin
      while Tails (Lo, M) > Target loop
         Hi := Lo;
         Lo := Lo * 2.0;
         if not Ops.Is_Finite (Lo) then
            return
              Fail
                (No_Value_Error ("the acceptance interval has no lower end"));
         end if;
      end loop;
      for K in 1 .. Steps loop
         Mid := Lo + (Hi - Lo) * 0.5;
         exit when Mid <= Lo or else Mid >= Hi;
         if Tails (Mid, M) > Target then
            Hi := Mid;
         else
            Lo := Mid;
         end if;
      end loop;
      return (True, Lo + (Hi - Lo) * 0.5);
   end X1_Below;

   function Accept_Interval (M, Cl, D : Real) return Pair_Result is
   begin
      if M >= D then
         return (True, [M - D, M + D]);
      elsif M <= 0.0 then
         if Cl >= 0.5 then
            declare
               Z : constant N.Result := N.Z_From_P (1.0 - Cl);
            begin
               return
                 (if Z.Success
                  then (True, [-Ops.Infinity, Z.Value])
                  else Fail_Pair (Z.Fault));
            end;
         end if;
         declare
            Z : constant N.Result := N.Z_From_P (0.5 - Cl);
         begin
            return
              (if Z.Success
               then (True, [-Z.Value, 0.0])
               else Fail_Pair (Z.Fault));
         end;
      end if;
      declare
         X1 : constant Result := X1_Below (M, Cl);
      begin
         if not X1.Success then
            return Fail_Pair (X1.Fault);
         end if;
         return
           (True,
            [X1.Value,
             M + Ops.Sqrt (M * M - 2.0 * X1.Value * M)]);
      end;
   end Accept_Interval;

   function Fc_Gauss_Acceptance (M, Cl : Real) return Pair_Result is
      V : C.Verdict := C.Check_Finite ("m", M);
   begin
      if V.Ok and then M < 0.0 then
         return Fail_Pair (Invalid ("m", "must be at least 0"));
      elsif V.Ok then
         V := C.Check_Level ("cl", Cl);
      end if;
      if not V.Ok then
         return Fail_Pair (V.Fault);
      end if;
      declare
         D : constant Result := Half_Width (Cl);
      begin
         return
           (if D.Success
            then Accept_Interval (M, Cl, D.Value)
            else Fail_Pair (D.Fault));
      end;
   end Fc_Gauss_Acceptance;

   function Fc_Gauss_Interval (X, Cl : Real) return Pair_Result is
      V      : C.Verdict := C.Check_Finite ("x", X);
      D      : Result;
      A0     : Pair_Result;
      M_Lo   : Real;
      M_Hi   : Real;
      Lo, Hi : Real;
      Mid    : Real;
   begin
      if V.Ok then
         V := C.Check_Level ("cl", Cl);
      end if;
      if not V.Ok then
         return Fail_Pair (V.Fault);
      end if;
      D := Half_Width (Cl);
      if not D.Success then
         return Fail_Pair (D.Fault);
      end if;
      A0 := Accept_Interval (0.0, Cl, D.Value);
      if not A0.Success then
         return A0;
      end if;
      if X >= 0.0 then
         M_Hi := X + D.Value;
      else
         if A0.Value (1) > X then
            return
              Fail_Pair
                (No_Value_Error ("x lies in no acceptance interval"));
         end if;
         Lo := 0.0;
         Hi := D.Value;
         for K in 1 .. Steps loop
            Mid := Lo + (Hi - Lo) * 0.5;
            exit when Mid <= Lo or else Mid >= Hi;
            declare
               X1 : constant Result := X1_Below (Mid, Cl);
            begin
               if not X1.Success then
                  return Fail_Pair (X1.Fault);
               end if;
               if X1.Value < X then
                  Lo := Mid;
               else
                  Hi := Mid;
               end if;
            end;
         end loop;
         M_Hi := Lo + (Hi - Lo) * 0.5;
      end if;
      if X <= A0.Value (2) then
         M_Lo := 0.0;
      elsif X >= 2.0 * D.Value then
         M_Lo := X - D.Value;
      else
         Lo := 0.0;
         Hi := D.Value;
         for K in 1 .. Steps loop
            Mid := Lo + (Hi - Lo) * 0.5;
            exit when Mid <= Lo or else Mid >= Hi;
            declare
               A : constant Pair_Result := Accept_Interval (Mid, Cl, D.Value);
            begin
               if not A.Success then
                  return A;
               end if;
               if A.Value (2) < X then
                  Lo := Mid;
               else
                  Hi := Mid;
               end if;
            end;
         end loop;
         M_Lo := Lo + (Hi - Lo) * 0.5;
      end if;
      return (True, [M_Lo, M_Hi]);
   end Fc_Gauss_Interval;

   function Fc_Gauss_Interval_Sigma (X, Sigma, Cl : Real) return Pair_Result
   is
      V : C.Verdict := C.Check_Finite ("x", X);
   begin
      if V.Ok then
         V := C.Check_Positive ("sigma", Sigma);
      end if;
      if not V.Ok then
         return Fail_Pair (V.Fault);
      end if;
      declare
         R      : constant Pair_Result := Fc_Gauss_Interval (X / Sigma, Cl);
         Lo, Hi : Real;
      begin
         if not R.Success then
            return R;
         end if;
         Lo := R.Value (1) * Sigma;
         Hi := R.Value (2) * Sigma;
         return
           (if Ops.Is_Finite (Lo) and then Ops.Is_Finite (Hi)
            then (True, [Lo, Hi])
            else
              Fail_Pair
                (No_Value_Error ("the scaled interval is not finite")));
      end;
   end Fc_Gauss_Interval_Sigma;
end Ricemath_Phys_Stats.Z_Bi_Fc_Gauss;
