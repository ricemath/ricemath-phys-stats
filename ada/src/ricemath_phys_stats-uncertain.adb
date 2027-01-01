with Ricemath_Phys_Stats.Asimov;
with Ricemath_Phys_Stats.Asymptotic;
with Ricemath_Phys_Stats.Counting;
with Ricemath_Phys_Stats.Fc_Poisson;
with Ricemath_Phys_Stats.Lee;
with Ricemath_Phys_Stats.Poisson;
with Ricemath_Phys_Stats.Float_Ops;
with Ricemath_Phys_Stats.Limits;
with Ricemath_Phys_Stats.Onoff;
with Ricemath_Phys_Stats.Normal;

package body Ricemath_Phys_Stats.Uncertain
  with SPARK_Mode => Off
is
   package Ops is new Ricemath_Phys_Stats.Float_Ops (Real);
   package Plain_Normal is new Ricemath_Phys_Stats.Normal (Real);
   package Plain_Asimov is new Ricemath_Phys_Stats.Asimov (Real);

   package Plain_Asym is new Ricemath_Phys_Stats.Asymptotic (Real);
   package Plain_Onoff is new Ricemath_Phys_Stats.Onoff (Real);
   package Plain_Limits is new Ricemath_Phys_Stats.Limits (Real);

   package Plain_Count is new Ricemath_Phys_Stats.Counting (Real);
   package Plain_Lee is new Ricemath_Phys_Stats.Lee (Real);
   package Plain_Pois is new Ricemath_Phys_Stats.Poisson (Real);
   package Plain_Fc is new Ricemath_Phys_Stats.Fc_Poisson (Real);

   Inv_Sqrt_Tau : constant Real := 0.39894228040143267794;
   Two          : constant Real := 2.0;
   No_Input     : constant Note := (No_Note, (0, [others => ' ']));

   function Image (N : Note) return String
   is (case N.Kind is
         when No_Note    => "",
         when Near_Limit => "near_limit: " & Image (N.Input));

   function Std_Dev_Of
     (G, U : Gradient_Array; R : Correlation := Identity) return Real
   is
      Var           : Real := 0.0;
      A, B          : Real;
      Terms         : Gradient_Array := [others => 0.0];
      Scale, Scaled : Real := 0.0;
   begin
      for I in Gradient_Array'Range loop
         Terms (I) := (if U (I) = 0.0 then 0.0 else G (I) * U (I));
         Scale := Real'Max (Scale, abs Terms (I));
      end loop;
      for I in Gradient_Array'Range loop
         A := Terms (I);
         for J in Gradient_Array'Range loop
            B := Terms (J);
            if A /= 0.0 and then B /= 0.0 and then R (I, J) /= 0.0 then
               Var := Var + A * B * R (I, J);
            end if;
         end loop;
      end loop;
      if not Ops.Is_Finite (Var) then
         if not Ops.Is_Finite (Scale) or else Scale = 0.0 then
            return Ops.Infinity;
         end if;
         for I in Gradient_Array'Range loop
            A := Terms (I) / Scale;
            for J in Gradient_Array'Range loop
               B := Terms (J) / Scale;
               if A /= 0.0 and then B /= 0.0 and then R (I, J) /= 0.0 then
                  Scaled := Scaled + A * B * R (I, J);
               end if;
            end loop;
         end loop;
         return Scale * Ops.Sqrt (Real'Max (0.0, Scaled));
      end if;
      return (if Var > 0.0 then Ops.Sqrt (Var) else 0.0);
   end Std_Dev_Of;

   function Fail_3 (Name, Reason : String) return Measured_Result_3
   is (False, Invalid (Name, Reason));

   function Bad_Dev (M : Measured) return Boolean
   is (not Ops.Is_Finite (M.Std_Dev) or else M.Std_Dev < 0.0);

   function Bad_Correlation (R : Correlation) return Boolean is
   begin
      for I in Gradient_Array'Range loop
         if R (I, I) /= 1.0 then
            return True;
         end if;
         for J in Gradient_Array'Range loop
            if not Ops.Is_Finite (R (I, J))
              or else R (I, J) /= R (J, I)
              or else abs R (I, J) > 1.0
            then
               return True;
            end if;
         end loop;
      end loop;
      return False;
   end Bad_Correlation;

   --  Near-limit note when value +/- 2 std_dev leaves [Lo, Hi).
   function Range_Note (Name : String; M : Measured; Lo, Hi : Real) return Note
   is (if M.Value - Two * M.Std_Dev < Lo
         or else M.Value + Two * M.Std_Dev >= Hi
       then (Near_Limit, To_Text (Name))
       else No_Input);

   function Fail (Name, Reason : String) return Measured_Result
   is (False, Invalid (Name, Reason));

   function Finish
     (Value : Real;
      G, U  : Gradient_Array;
      Count : Natural;
      R     : Correlation;
      N     : Note) return Measured_Result
   is
      S : constant Real := Std_Dev_Of (G, U, R);
   begin
      if not Ops.Is_Finite (S)
        or else not Ops.Is_Finite (G (1))
        or else not Ops.Is_Finite (G (2))
      then
         return (False, No_Value_Error ("uncertainty is not available"));
      end if;
      return (True, Value, S, N, Count, G);
   end Finish;

   function Normal_Sf (Z : Measured) return Measured_Result is
      P : constant Plain_Normal.Result := Plain_Normal.Normal_Sf (Z.Value);
   begin
      if Bad_Dev (Z) then
         return Fail ("std_dev", "z: must be finite and not negative");
      elsif not P.Success then
         return (False, P.Fault);
      end if;
      return
        Finish
          (P.Value,
           [(if Ops.Is_Finite (Z.Value)
             then -Inv_Sqrt_Tau * Ops.Exp (-0.5 * Z.Value * Z.Value)
             else 0.0),
            0.0],
           [Z.Std_Dev, 0.0],
           1,
           Identity,
           No_Input);
   end Normal_Sf;

   function Normal_Cdf (Z : Measured) return Measured_Result is
      R : constant Measured_Result := Normal_Sf (Z);
      P : constant Plain_Normal.Result := Plain_Normal.Normal_Cdf (Z.Value);
   begin
      if not R.Success or else not P.Success then
         return R;
      end if;
      return
        (True, P.Value, R.Std_Dev, R.Note, R.Count, [-R.Gradient (1), 0.0]);
   end Normal_Cdf;

   function Z_From_P (P : Measured) return Measured_Result is
      Z : constant Plain_Normal.Result := Plain_Normal.Z_From_P (P.Value);
   begin
      if Bad_Dev (P) then
         return Fail ("std_dev", "p: must be finite and not negative");
      elsif not Z.Success then
         return (False, Z.Fault);
      end if;
      declare
         Pdf : constant Real :=
           Inv_Sqrt_Tau * Ops.Exp (-0.5 * Z.Value * Z.Value);
      begin
         return
           Finish
             (Z.Value,
              [-1.0 / Pdf, 0.0],
              [P.Std_Dev, 0.0],
              1,
              Identity,
              Range_Note ("p", P, Real'Model_Small, 1.0));
      end;
   end Z_From_P;

   --  Shared body of the two Asimov forms.
   function Asimov_Pair
     (S, B : Measured; R : Correlation; Exclusion : Boolean)
      return Measured_Result
   is
      Plain      : constant Plain_Asimov.Result :=
        (if Exclusion
         then Plain_Asimov.Asimov_Exclusion_Z (S.Value, B.Value)
         else Plain_Asimov.Asimov_Discovery_Z (S.Value, B.Value));
      X, L, H, Z : Real;
      Gs, Gb     : Real;
      Ns         : constant Note := Range_Note ("s", S, 0.0, Real'Last);
      Nb         : constant Note :=
        Range_Note ("b", B, Real'Model_Small, Real'Last);
   begin
      if Bad_Dev (S) or else Bad_Dev (B) then
         return Fail ("std_dev", "must be finite and not negative");
      elsif Bad_Correlation (R) then
         return Fail ("correlation", "must be a valid correlation matrix");
      elsif not Plain.Success then
         return (False, Plain.Fault);
      end if;
      Z := Plain.Value;
      if Z = 0.0 then
         --  Right slope in s at the endpoint is 1/sqrt(b); b has slope 0.
         Gs := 1.0 / Ops.Sqrt (B.Value);
         Gb := 0.0;
      else
         X := S.Value / B.Value;
         L := Ops.Ln1p (X);
         if Exclusion then
            H := L - X;
            Gs := X / ((1.0 + X) * Z);
            Gb := -(H + X * X / (1.0 + X)) / Z;
         else
            H := (1.0 + X) * L - X;
            Gs := L / Z;
            Gb := (H - X * L) / Z;
         end if;
      end if;
      return
        Finish
          (Z,
           [Gs, Gb],
           [S.Std_Dev, B.Std_Dev],
           2,
           R,
           (if Ns.Kind = Near_Limit then Ns else Nb));
   end Asimov_Pair;

   function Asimov_Discovery_Z
     (S, B : Measured; R : Correlation := Identity) return Measured_Result
   is (Asimov_Pair (S, B, R, False));

   function Asimov_Exclusion_Z
     (S, B : Measured; R : Correlation := Identity) return Measured_Result
   is (Asimov_Pair (S, B, R, True));

   function Phi_Pdf (X : Real) return Real
   is (Inv_Sqrt_Tau * Ops.Exp (-0.5 * X * X));

   function One_Output (Value, Slope : Real; U : Real; N : Note) return Output
   is
      G : constant Real := (if U = 0.0 then 0.0 else Slope);
   begin
      if not Ops.Is_Finite (G) then
         return (Available => False);
      end if;
      return (True, Value, Std_Dev_Of ([G, 0.0], [U, 0.0]), N, [Slope, 0.0]);
   end One_Output;

   function P_Value_From_Q (Q : Measured) return Pair_Result is
      Plain  : constant Plain_Asym.Pair_Result :=
        Plain_Asym.P_Value_From_Q (Q.Value);
      Dz, Dp : Real;
      N      : constant Note := Range_Note ("q", Q, 0.0, Real'Last);
   begin
      if Bad_Dev (Q) then
         return
           (False, Invalid ("std_dev", "q: must be finite and not negative"));
      elsif not Plain.Success then
         return (False, Plain.Fault);
      end if;
      if Q.Value = 0.0 then
         Dz := Ops.Infinity;
         Dp := -Ops.Infinity;
      else
         Dz := 0.5 / Ops.Sqrt (Q.Value);
         Dp := -Phi_Pdf (Plain.Z) * Dz;
      end if;
      declare
         Op : constant Output := One_Output (Plain.P, Dp, Q.Std_Dev, N);
         Oz : constant Output := One_Output (Plain.Z, Dz, Q.Std_Dev, N);
      begin
         if not Op.Available and then not Oz.Available then
            return (False, No_Value_Error ("uncertainty is not available"));
         end if;
         return (True, [Op, Oz]);
      end;
   end P_Value_From_Q;

   function Two_Input_Output
     (Value : Real; G, U : Gradient_Array; R : Correlation; N : Note)
      return Output
   is
      Gu : constant Gradient_Array :=
        [(if U (1) = 0.0 then 0.0 else G (1)),
         (if U (2) = 0.0 then 0.0 else G (2))];
   begin
      if not Ops.Is_Finite (Gu (1)) or else not Ops.Is_Finite (Gu (2)) then
         return (Available => False);
      end if;
      return (True, Value, Std_Dev_Of (Gu, U, R), N, G);
   end Two_Input_Output;

   function P_Value_Q_Tilde
     (Q, Mu_Over_Sigma : Measured; R : Correlation := Identity)
      return Pair_Result
   is
      Plain : constant Plain_Asym.Pair_Result :=
        Plain_Asym.P_Value_Q_Tilde (Q.Value, Mu_Over_Sigma.Value);
      M     : constant Real := Mu_Over_Sigma.Value;
      Dzq   : Real;
      Dzm   : Real;
      Nq    : constant Note := Range_Note ("q", Q, 0.0, Real'Last);
      Nm    : constant Note :=
        Range_Note
          ("mu_over_sigma", Mu_Over_Sigma, Real'Model_Small, Real'Last);
      N     : constant Note := (if Nq.Kind = Near_Limit then Nq else Nm);
      U     : constant Gradient_Array := [Q.Std_Dev, Mu_Over_Sigma.Std_Dev];
   begin
      if Bad_Dev (Q) or else Bad_Dev (Mu_Over_Sigma) then
         return
           (False, Invalid ("std_dev", "must be finite and not negative"));
      elsif Bad_Correlation (R) then
         return
           (False,
            Invalid ("correlation", "must be a valid correlation matrix"));
      elsif not Plain.Success then
         return (False, Plain.Fault);
      end if;
      if Q.Value <= M * M then
         Dzq :=
           (if Q.Value = 0.0 then Ops.Infinity else 0.5 / Ops.Sqrt (Q.Value));
         Dzm := 0.0;
      else
         Dzq := 0.5 / M;
         Dzm := 0.5 - Q.Value / (Two * M * M);
      end if;
      declare
         Pdf : constant Real := Phi_Pdf (Plain.Z);
         Op  : constant Output :=
           Two_Input_Output (Plain.P, [-Pdf * Dzq, -Pdf * Dzm], U, R, N);
         Oz  : constant Output :=
           Two_Input_Output (Plain.Z, [Dzq, Dzm], U, R, N);
      begin
         if not Op.Available and then not Oz.Available then
            return (False, No_Value_Error ("uncertainty is not available"));
         end if;
         return (True, [Op, Oz]);
      end;
   end P_Value_Q_Tilde;

   function Std_Dev_3 (G, U : Gradient_Array_3; R : Correlation_3) return Real
   is
      Var           : Real := 0.0;
      A, B          : Real;
      Terms         : Gradient_Array_3 := [others => 0.0];
      Scale, Scaled : Real := 0.0;
   begin
      for I in Gradient_Array_3'Range loop
         Terms (I) := (if U (I) = 0.0 then 0.0 else G (I) * U (I));
         Scale := Real'Max (Scale, abs Terms (I));
      end loop;
      for I in Gradient_Array_3'Range loop
         A := Terms (I);
         for J in Gradient_Array_3'Range loop
            B := Terms (J);
            if A /= 0.0 and then B /= 0.0 and then R (I, J) /= 0.0 then
               Var := Var + A * B * R (I, J);
            end if;
         end loop;
      end loop;
      if not Ops.Is_Finite (Var) then
         if not Ops.Is_Finite (Scale) or else Scale = 0.0 then
            return Ops.Infinity;
         end if;
         for I in Gradient_Array_3'Range loop
            A := Terms (I) / Scale;
            for J in Gradient_Array_3'Range loop
               B := Terms (J) / Scale;
               if A /= 0.0 and then B /= 0.0 and then R (I, J) /= 0.0 then
                  Scaled := Scaled + A * B * R (I, J);
               end if;
            end loop;
         end loop;
         return Scale * Ops.Sqrt (Real'Max (0.0, Scaled));
      end if;
      return (if Var > 0.0 then Ops.Sqrt (Var) else 0.0);
   end Std_Dev_3;

   function Bad_Correlation_3 (R : Correlation_3) return Boolean is
   begin
      for I in Gradient_Array_3'Range loop
         if R (I, I) /= 1.0 then
            return True;
         end if;
         for J in Gradient_Array_3'Range loop
            if not Ops.Is_Finite (R (I, J))
              or else R (I, J) /= R (J, I)
              or else abs R (I, J) > 1.0
            then
               return True;
            end if;
         end loop;
      end loop;
      return False;
   end Bad_Correlation_3;

   --  A slope of an exact input may be nonfinite; the others must be finite.
   function Finish_3
     (Value : Real; G, U : Gradient_Array_3; R : Correlation_3; N : Note)
      return Measured_Result_3 is
   begin
      for I in Gradient_Array_3'Range loop
         if U (I) /= 0.0 and then not Ops.Is_Finite (G (I)) then
            return (False, No_Value_Error ("uncertainty is not available"));
         end if;
      end loop;
      declare
         S : constant Real := Std_Dev_3 (G, U, R);
      begin
         if not Ops.Is_Finite (S) then
            return (False, No_Value_Error ("uncertainty is not available"));
         end if;
         return (True, Value, S, N, G);
      end;
   end Finish_3;

   function Check_3
     (A, B, C : Measured; R : Correlation_3) return Measured_Result_3 is
   begin
      if Bad_Dev (A) or else Bad_Dev (B) or else Bad_Dev (C) then
         return Fail_3 ("std_dev", "must be finite and not negative");
      elsif Bad_Correlation_3 (R) then
         return Fail_3 ("correlation", "must be a valid correlation matrix");
      end if;
      return (True, 0.0, 0.0, No_Input, [others => 0.0]);
   end Check_3;

   function First_Note (A, B, C : Note) return Note
   is (if A.Kind = Near_Limit then A elsif B.Kind = Near_Limit then B else C);

   function Lee_Form
     (Trials : Boolean; Q, N_Ref, Q_Ref : Measured; R : Correlation_3)
      return Measured_Result_3
   is
      Plain : constant Plain_Lee.Result :=
        (if Trials
         then Plain_Lee.Trials_Factor (Q.Value, N_Ref.Value, Q_Ref.Value)
         else
           Plain_Lee.Gross_Vitells_P_Global
             (Q.Value, N_Ref.Value, Q_Ref.Value));
      Bad   : constant Measured_Result_3 := Check_3 (Q, N_Ref, Q_Ref, R);
      E     : constant Real := Ops.Exp (-(Q.Value - Q_Ref.Value) * 0.5);
      Z     : constant Real := Ops.Sqrt (Q.Value);
      Dp    : constant Real :=
        (if Q.Value = 0.0 then -Ops.Infinity else -Phi_Pdf (Z) / (Two * Z));
      P     : constant Real := Plain_Normal.Normal_Sf (Z).Value;
      Gv    : constant Real := P + N_Ref.Value * E;
      Dg    : constant Gradient_Array_3 :=
        [Dp - 0.5 * N_Ref.Value * E, E, 0.5 * N_Ref.Value * E];
      G     : Gradient_Array_3;
      Nq    : constant Note := Range_Note ("q", Q, 0.0, Real'Last);
      Nn    : constant Note := Range_Note ("n_ref", N_Ref, 0.0, Real'Last);
      Nr    : constant Note := Range_Note ("q_ref", Q_Ref, 0.0, Real'Last);
   begin
      if not Bad.Success then
         return Bad;
      elsif not Plain.Success then
         return (False, Plain.Fault);
      end if;
      G :=
        (if Trials
         then [Dg (1) / P - Gv * Dp / (P * P), Dg (2) / P, Dg (3) / P]
         else Dg);
      return
        Finish_3
          (Plain.Value,
           G,
           [Q.Std_Dev, N_Ref.Std_Dev, Q_Ref.Std_Dev],
           R,
           First_Note (Nq, Nn, Nr));
   end Lee_Form;

   function Gross_Vitells_P_Global
     (Q, N_Ref, Q_Ref : Measured; R : Correlation_3 := Identity_3)
      return Measured_Result_3
   is (Lee_Form (False, Q, N_Ref, Q_Ref, R));

   function Trials_Factor
     (Q, N_Ref, Q_Ref : Measured; R : Correlation_3 := Identity_3)
      return Measured_Result_3
   is (Lee_Form (True, Q, N_Ref, Q_Ref, R));

   function Expected_Cls_Limit
     (Sigma, Cl, N_Sigma : Measured; R : Correlation_3 := Identity_3)
      return Measured_Result_3
   is
      Bad   : constant Measured_Result_3 := Check_3 (Sigma, Cl, N_Sigma, R);
      Plain : constant Plain_Asym.Result :=
        Plain_Asym.Expected_Cls_Limit (Sigma.Value, Cl.Value, N_Sigma.Value);
      Cn    : constant Real := Plain_Normal.Normal_Cdf (N_Sigma.Value).Value;
      Ns    : constant Note := Range_Note ("sigma", Sigma, 0.0, Real'Last);
      Nc    : constant Note := Range_Note ("cl", Cl, 0.0, 1.0);
   begin
      if not Bad.Success then
         return Bad;
      elsif not Plain.Success then
         return (False, Plain.Fault);
      end if;
      declare
         P  : constant Real := (1.0 - Cl.Value) * Cn;
         Zr : constant Plain_Normal.Result := Plain_Normal.Z_From_P (P);
      begin
         if not Zr.Success then
            return (False, Zr.Fault);
         end if;
         declare
            Pz : constant Real := Phi_Pdf (Zr.Value);
         begin
            return
              Finish_3
                (Plain.Value,
                 [Zr.Value + N_Sigma.Value,
                  Sigma.Value * Cn / Pz,
                  Sigma.Value
                  * (1.0 - (1.0 - Cl.Value) * Phi_Pdf (N_Sigma.Value) / Pz)],
                 [Sigma.Std_Dev, Cl.Std_Dev, N_Sigma.Std_Dev],
                 R,
                 (if Ns.Kind = Near_Limit then Ns else Nc));
         end;
      end;
   end Expected_Cls_Limit;

   function Central_Interval (N : Natural; Cl : Measured) return Pair_Result is
      Plain : constant Plain_Limits.Pair_Result :=
        Plain_Limits.Central_Interval (N, Cl.Value);
      Note  : constant Uncertain.Note := Range_Note ("cl", Cl, 0.0, 1.0);
   begin
      if Bad_Dev (Cl) then
         return
           (False, Invalid ("std_dev", "cl: must be finite and not negative"));
      elsif not Plain.Success then
         return (False, Plain.Fault);
      end if;
      declare
         Lo : constant Real := Plain.Value (1);
         Up : constant Real := Plain.Value (2);
         --  The limits solve SF(n, lo) = CDF(n, up) = (1 - cl) / 2.
         Gl : constant Real :=
           (if N = 0
            then 0.0
            else
              -0.5
              / Plain_Limits.P.Pmf (Plain_Limits.P.Wide_Count (N - 1), Lo));
         Gu : constant Real :=
           0.5 / Plain_Limits.P.Pmf (Plain_Limits.P.Wide_Count (N), Up);
      begin
         return
           (True,
            [One_Output (Lo, Gl, Cl.Std_Dev, Note),
             One_Output (Up, Gu, Cl.Std_Dev, Note)]);
      end;
   end Central_Interval;

   function Bad_Correlation_4 (R : Correlation_4) return Boolean is
   begin
      for I in 1 .. 4 loop
         if R (I, I) /= 1.0 then
            return True;
         end if;
         for J in 1 .. 4 loop
            if not Ops.Is_Finite (R (I, J))
              or else R (I, J) /= R (J, I)
              or else abs R (I, J) > 1.0
            then
               return True;
            end if;
         end loop;
      end loop;
      return False;
   end Bad_Correlation_4;

   function Fc_Interval
     (N                   : Natural;
      B, Cl, Step, Mu_Max : Measured;
      R                   : Correlation_4 := Identity_4) return Pair_Result_4
   is
      Plain : constant Plain_Fc.Interval_Result :=
        Plain_Fc.Fc_Interval (N, B.Value, Cl.Value, Step.Value, Mu_Max.Value);
      Ins   : constant array (1 .. 4) of Measured := [B, Cl, Step, Mu_Max];
      Moved : array (1 .. 2) of Boolean := [False, False];
      Nb    : constant Note :=
        Range_Note ("b", B, 0.0, Real (Ricemath_Phys_Stats.Max_Mean));
      Nc    : constant Note := Range_Note ("cl", Cl, 0.0, 1.0);
      Ns    : constant Note := Range_Note ("step", Step, 0.0, Real'Last);
      Nm    : constant Note := Range_Note ("mu_max", Mu_Max, 0.0, Real'Last);
      Warn  : constant Note :=
        (if Nb.Kind = Near_Limit
         then Nb
         elsif Nc.Kind = Near_Limit
         then Nc
         elsif Ns.Kind = Near_Limit
         then Ns
         else Nm);
   begin
      if (for some M of Ins => Bad_Dev (M)) then
         return
           (False, Invalid ("std_dev", "must be finite and not negative"));
      elsif Bad_Correlation_4 (R) then
         return
           (False,
            Invalid ("correlation", "must be a valid correlation matrix"));
      elsif not Plain.Success then
         return (False, Plain.Fault);
      end if;
      for I in Ins'Range loop
         if Ins (I).Std_Dev > 0.0 then
            for Sign in 1 .. 2 loop
               declare
                  Y : array (1 .. 4) of Real :=
                    [B.Value, Cl.Value, Step.Value, Mu_Max.Value];
               begin
                  Y (I) :=
                    Y (I) + (if Sign = 1 then -Two else Two) * Ins (I).Std_Dev;
                  declare
                     W : constant Plain_Fc.Interval_Result :=
                       Plain_Fc.Fc_Interval (N, Y (1), Y (2), Y (3), Y (4));
                  begin
                     if W.Success then
                        for K in 1 .. 2 loop
                           Moved (K) :=
                             Moved (K) or else W.Value (K) /= Plain.Value (K);
                        end loop;
                     end if;
                  end;
               end;
            end loop;
         end if;
      end loop;
      declare
         function Make (K : Positive) return Output_4
         is (if Moved (K)
             then (Available => False)
             else (True, Plain.Value (K), 0.0, Warn, [others => 0.0]));
      begin
         if Moved (1) and then Moved (2) then
            return (False, No_Value_Error ("uncertainty is not available"));
         end if;
         return (True, [Make (1), Make (2)]);
      end;
   end Fc_Interval;

   --  A value with its three partial derivatives.
   type Dual is record
      V : Real;
      D : Gradient_Array_3;
   end record;

   function Var (V : Real; I : Positive) return Dual
   is (V, [for K in 1 .. 3 => (if K = I then 1.0 else 0.0)]);

   function "+" (A, B : Dual) return Dual
   is (A.V + B.V, [for K in 1 .. 3 => A.D (K) + B.D (K)]);

   function "-" (A, B : Dual) return Dual
   is (A.V - B.V, [for K in 1 .. 3 => A.D (K) - B.D (K)]);

   function "*" (A, B : Dual) return Dual
   is (A.V * B.V, [for K in 1 .. 3 => A.D (K) * B.V + A.V * B.D (K)]);

   function "/" (A, B : Dual) return Dual
   is (A.V / B.V,
       [for K in 1 .. 3 => (A.D (K) * B.V - A.V * B.D (K)) / (B.V * B.V)]);

   --  g (x) = ln (1 + x) - x.
   function G_Of (A : Dual) return Dual
   is (Ops.Ln1p (A.V) - A.V,
       [for K in 1 .. 3 => A.D (K) * (-A.V / (1.0 + A.V))]);

   function Ln1p_Of (A : Dual) return Dual
   is (Ops.Ln1p (A.V), [for K in 1 .. 3 => A.D (K) / (1.0 + A.V)]);

   function Asimov_Discovery_Z_Unc
     (S, B, Sigma_B : Measured; R : Correlation_3 := Identity_3)
      return Measured_Result_3
   is
      Bad   : constant Measured_Result_3 := Check_3 (S, B, Sigma_B, R);
      Plain : constant Plain_Asimov.Result :=
        Plain_Asimov.Asimov_Discovery_Z_Unc (S.Value, B.Value, Sigma_B.Value);
      Sf    : constant Real := S.Value;
      Bf    : constant Real := B.Value;
      S2f   : constant Real := Sigma_B.Value * Sigma_B.Value;
      Ns    : constant Note := Range_Note ("s", S, 0.0, Real'Last);
      Nb    : constant Note := Range_Note ("b", B, 0.0, Real'Last);
      Ng    : constant Note := Range_Note ("sigma_b", Sigma_B, 0.0, Real'Last);
      G     : Gradient_Array_3;
   begin
      if not Bad.Success then
         return Bad;
      elsif not Plain.Success then
         return (False, Plain.Fault);
      end if;
      if S2f <= 0.0 then
         declare
            Z : constant Real := Plain.Value;
            X : constant Real := Sf / Bf;
         begin
            if Sf = 0.0 or else Z = 0.0 then
               G := [1.0 / Ops.Sqrt (Bf), 0.0, 0.0];
            else
               G := [Ops.Ln1p (X) / Z, (Ops.Ln1p (X) - X) / Z, 0.0];
            end if;
         end;
      elsif Sf = 0.0 or else Plain.Value = 0.0 then
         G := [1.0 / Ops.Sqrt (Bf + S2f), 0.0, 0.0];
      else
         declare
            Ds : constant Dual := Var (Sf, 1);
            Db : constant Dual := Var (Bf, 2);
            Dg : constant Dual := Var (Sigma_B.Value, 3);
            S2 : constant Dual := Dg * Dg;
            Sb : constant Dual := Ds + Db;
            D  : constant Dual := Db * Db + Sb * S2;
            A  : constant Dual := Ds * Db / D;
            C  : constant Dual := Db + S2;
            Bb : constant Dual := S2 * Ds / (Db * C);
            Cc : constant Dual := Db * Db / S2;
            Q2 : Dual;
         begin
            if Sf <= 0.5 * Bf then
               declare
                  Hh   : constant Dual := Ds * Db;
                  Lead : constant Dual := Hh * Hh / (D * C);
               begin
                  Q2 := Lead + Sb * G_Of (A) - Cc * G_Of (Bb);
               end;
            else
               Q2 := Sb * Ln1p_Of (A) - Cc * Ln1p_Of (Bb);
            end if;
            if Q2.V <= 0.0 then
               return (False, No_Value_Error ("uncertainty is not available"));
            end if;
            declare
               Zf : constant Real := Ops.Sqrt (Two * Q2.V);
            begin
               G := [for K in 1 .. 3 => Q2.D (K) / Zf];
            end;
         end;
      end if;
      return
        Finish_3
          (Plain.Value,
           G,
           [S.Std_Dev, B.Std_Dev, Sigma_B.Std_Dev],
           R,
           First_Note (Ns, Nb, Ng));
   end Asimov_Discovery_Z_Unc;

   function Cls_From_Q
     (Q, Q_Asimov : Measured; R : Correlation := Identity)
      return Measured_Result
   is
      Plain  : constant Plain_Asym.Result :=
        Plain_Asym.Cls_From_Q (Q.Value, Q_Asimov.Value);
      A, B   : Real;
      N, D   : Real;
      Gq, Ga : Real;
      Nq     : constant Note := Range_Note ("q", Q, 0.0, Real'Last);
      Na     : constant Note :=
        Range_Note ("q_asimov", Q_Asimov, 0.0, Real'Last);
   begin
      if Bad_Dev (Q) or else Bad_Dev (Q_Asimov) then
         return Fail ("std_dev", "must be finite and not negative");
      elsif Bad_Correlation (R) then
         return Fail ("correlation", "must be a valid correlation matrix");
      elsif not Plain.Success then
         return (False, Plain.Fault);
      end if;
      A := Ops.Sqrt (Q.Value);
      B := Ops.Sqrt (Q_Asimov.Value);
      N := Plain_Normal.Normal_Sf (A).Value;
      D := Plain_Normal.Normal_Cdf (B - A).Value;
      Gq :=
        (if A = 0.0
         then Real'Last * 2.0
         else (-Phi_Pdf (A) / D + N * Phi_Pdf (B - A) / (D * D)) / (Two * A));
      Ga :=
        (if B = 0.0
         then -(Real'Last * 2.0)
         else -N * Phi_Pdf (B - A) / (Two * B * D * D));
      return
        Finish
          (Plain.Value,
           [Gq, Ga],
           [Q.Std_Dev, Q_Asimov.Std_Dev],
           2,
           R,
           (if Nq.Kind = Near_Limit then Nq else Na));
   end Cls_From_Q;

   function Li_Ma_Z
     (N_On, N_Off : Natural; Alpha : Measured) return Measured_Result
   is
      Plain : constant Plain_Onoff.Result :=
        Plain_Onoff.Li_Ma_Z (N_On, N_Off, Alpha.Value);
      C_On  : constant Real := Real (N_On);
      C_Off : constant Real := Real (N_Off);
      A     : constant Real := Alpha.Value;
      G     : Real;
   begin
      if Bad_Dev (Alpha) then
         return Fail ("std_dev", "alpha: must be finite and not negative");
      elsif not Plain.Success then
         return (False, Plain.Fault);
      end if;
      if N_On = 0 and then N_Off = 0 then
         G := 0.0;
      elsif abs Plain.Value < Real'Model_Small then
         G := -Ops.Sqrt ((C_On + C_Off) / A) / (1.0 + A);
      else
         G := -abs (C_On - A * C_Off) / (A * (1.0 + A) * abs Plain.Value);
      end if;
      return
        Finish
          (Plain.Value,
           [G, 0.0],
           [Alpha.Std_Dev, 0.0],
           1,
           Identity,
           Range_Note ("alpha", Alpha, 0.0, Real'Last));
   end Li_Ma_Z;

   function Lower_Limit (N : Natural; Cl : Measured) return Measured_Result is
      Plain : constant Plain_Limits.Result :=
        Plain_Limits.Lower_Limit (N, Cl.Value);
      G     : Real;
   begin
      if Bad_Dev (Cl) then
         return Fail ("std_dev", "cl: must be finite and not negative");
      elsif not Plain.Success then
         return (False, Plain.Fault);
      end if;
      G :=
        (if N = 0
         then 0.0
         else
           -1.0
           / Plain_Limits.P.Pmf
               (Plain_Limits.P.Wide_Count (N - 1), Plain.Value));
      return
        Finish
          (Plain.Value,
           [G, 0.0],
           [Cl.Std_Dev, 0.0],
           1,
           Identity,
           Range_Note ("cl", Cl, 0.0, 1.0));
   end Lower_Limit;

   function Upper_Limit (N : Natural; Cl : Measured) return Measured_Result is
      Plain : constant Plain_Limits.Result :=
        Plain_Limits.Upper_Limit (N, Cl.Value);
   begin
      if Bad_Dev (Cl) then
         return Fail ("std_dev", "cl: must be finite and not negative");
      elsif not Plain.Success then
         return (False, Plain.Fault);
      end if;
      return
        Finish
          (Plain.Value,
           [1.0
            / Plain_Limits.P.Pmf (Plain_Limits.P.Wide_Count (N), Plain.Value),
            0.0],
           [Cl.Std_Dev, 0.0],
           1,
           Identity,
           Range_Note ("cl", Cl, 0.0, 1.0));
   end Upper_Limit;

   Mean_Top : constant Real := Real (Max_Mean) * (1.0 + Real'Epsilon);

   --  Shared body of the three Poisson forms; Kind 0 pmf, 1 cdf, 2 sf.
   function Poisson_Form
     (N : Natural; Mu : Measured; Kind : Natural) return Measured_Result
   is
      Plain : constant Plain_Pois.Result :=
        (case Kind is
           when 0      => Plain_Pois.Poisson_Pmf (N, Mu.Value),
           when 1      => Plain_Pois.Poisson_Cdf (N, Mu.Value),
           when others => Plain_Pois.Poisson_Sf (N, Mu.Value));
      W     : constant Plain_Pois.Wide_Count := Plain_Pois.Wide_Count (N);
      G     : Real;
   begin
      if Bad_Dev (Mu) then
         return Fail ("std_dev", "mu: must be finite and not negative");
      elsif not Plain.Success then
         return (False, Plain.Fault);
      end if;
      declare
         Below : constant Real :=
           (if N = 0 then 0.0 else Plain_Pois.Pmf (W - 1, Mu.Value));
      begin
         G :=
           (case Kind is
              when 0      => Below - Plain_Pois.Pmf (W, Mu.Value),
              when 1      => -Plain_Pois.Pmf (W, Mu.Value),
              when others => Below);
      end;
      return
        Finish
          (Plain.Value,
           [G, 0.0],
           [Mu.Std_Dev, 0.0],
           1,
           Identity,
           Range_Note ("mu", Mu, 0.0, Mean_Top));
   end Poisson_Form;

   function Poisson_Pmf (N : Natural; Mu : Measured) return Measured_Result
   is (Poisson_Form (N, Mu, 0));

   function Poisson_Cdf (N : Natural; Mu : Measured) return Measured_Result
   is (Poisson_Form (N, Mu, 1));

   function Poisson_Sf (N : Natural; Mu : Measured) return Measured_Result
   is (Poisson_Form (N, Mu, 2));

   function Discovery_P_Value (N : Natural; B : Measured) return Pair_Result is
      Plain : constant Plain_Count.Pair_Result :=
        Plain_Count.Discovery_P_Value (N, B.Value);
      Gp    : Real := 0.0;
      Nt    : Note;
   begin
      if Bad_Dev (B) then
         return
           (False, Invalid ("std_dev", "b: must be finite and not negative"));
      elsif not Plain.Success then
         return (False, Plain.Fault);
      end if;
      if N > 0 then
         declare
            Pmf : constant Plain_Pois.Result :=
              Plain_Pois.Poisson_Pmf (N - 1, B.Value);
         begin
            if Pmf.Success then
               Gp := Pmf.Value;
            end if;
         end;
      end if;
      Nt := Range_Note ("b", B, 0.0, Real (Max_Mean));
      declare
         Op : constant Output :=
           One_Output (Plain.Value (1), Gp, B.Std_Dev, Nt);
         Oz : constant Output :=
           One_Output
             (Plain.Value (2), -Gp / Phi_Pdf (Plain.Value (2)), B.Std_Dev, Nt);
      begin
         if not Op.Available and then not Oz.Available then
            return (False, No_Value_Error ("uncertainty is not available"));
         end if;
         return (True, [Op, Oz]);
      end;
   end Discovery_P_Value;

   function Lr_Discovery_Z (N : Natural; B : Measured) return Measured_Result
   is
      Plain : constant Plain_Count.Result :=
        Plain_Count.Lr_Discovery_Z (N, B.Value);
      G     : Real;
   begin
      if Bad_Dev (B) then
         return Fail ("std_dev", "b: must be finite and not negative");
      elsif not Plain.Success then
         return (False, Plain.Fault);
      end if;
      if N = 0 then
         G := -1.0 / Ops.Sqrt (Two * B.Value);
      elsif Plain.Value = 0.0 then
         G := -1.0 / Ops.Sqrt (B.Value);
      else
         G := -abs (Real (N) - B.Value) / (B.Value * abs Plain.Value);
      end if;
      return
        Finish
          (Plain.Value,
           [G, 0.0],
           [B.Std_Dev, 0.0],
           1,
           Identity,
           Range_Note ("b", B, 0.0, Real (Max_Mean)));
   end Lr_Discovery_Z;

   function Sidak_P_Global
     (P_Local, Trials : Measured; R : Correlation := Identity)
      return Measured_Result
   is
      Plain : constant Plain_Lee.Result :=
        Plain_Lee.Sidak_P_Global (P_Local.Value, Trials.Value);
      Np    : constant Note := Range_Note ("p_local", P_Local, 0.0, 1.0);
      Nt    : constant Note := Range_Note ("trials", Trials, 1.0, Real'Last);
      P     : constant Real := P_Local.Value;
      N     : constant Real := Trials.Value;
      L     : Real;
      G     : Gradient_Array;
   begin
      if Bad_Dev (P_Local) or else Bad_Dev (Trials) then
         return Fail ("std_dev", "must be finite and not negative");
      elsif Bad_Correlation (R) then
         return Fail ("correlation", "must be a valid correlation matrix");
      elsif not Plain.Success then
         return (False, Plain.Fault);
      end if;
      if P >= 1.0 then
         G := [(if N <= 1.0 then 1.0 else 0.0), 0.0];
      else
         L := Ops.Ln1p (-P);
         G := [N * Ops.Exp ((N - 1.0) * L), -L * Ops.Exp (N * L)];
      end if;
      return
        Finish
          (Plain.Value,
           G,
           [P_Local.Std_Dev, Trials.Std_Dev],
           2,
           R,
           (if Np.Kind = Near_Limit then Np else Nt));
   end Sidak_P_Global;

   --  Shared body of the two on/off forms; Q selects the statistic.
   function Onoff_Form
     (N_On, N_Off : Natural; Tau, S : Measured; R : Correlation; Q : Boolean)
      return Measured_Result
   is
      Plain : constant Plain_Onoff.Result :=
        (if Q
         then Plain_Onoff.Onoff_Q (N_On, N_Off, Tau.Value, S.Value)
         else Plain_Onoff.Onoff_Profile_B (N_On, N_Off, Tau.Value, S.Value));
      Prof  : constant Plain_Onoff.Result :=
        Plain_Onoff.Onoff_Profile_B (N_On, N_Off, Tau.Value, S.Value);
      T     : constant Real := Tau.Value;
      Sv    : constant Real := S.Value;
      Bf    : constant Real := (if Prof.Success then Prof.Value else 0.0);
      Nn    : constant Real := Real (N_On) + Real (N_Off);
      U1    : constant Real := 1.0 + T;
      U     : constant Gradient_Array := [Tau.Std_Dev, S.Std_Dev];

      function Term_Slope (N : Natural; E : Real) return Real
      is (if N = 0 then 1.0 else 1.0 - Real (N) / E);

      function Grad (Side_A : Boolean) return Gradient_Array is
         Bt, Bs : Real;
         Fb     : constant Real := 2.0 * U1 * Bf + U1 * Sv - Nn;
      begin
         if N_Off = 0 then
            if Side_A and then Nn > 0.0 then
               Bt := -Nn / (U1 * U1);
               Bs := -1.0;
            else
               Bt := 0.0;
               Bs := 0.0;
            end if;
         else
            Bt := -(Bf * Bf + Sv * Bf) / Fb;
            Bs := (Real (N_Off) - U1 * Bf) / Fb;
         end if;
         if Q then
            declare
               D1 : constant Real := Term_Slope (N_On, Sv + Bf);
               D2 : constant Real := Term_Slope (N_Off, T * Bf);
            begin
               return
                 [2.0 * (D1 * Bt + D2 * (Bf + T * Bt)),
                  2.0 * (D1 * (1.0 + Bs) + D2 * T * Bs)];
            end;
         else
            return [Bt, Bs];
         end if;
      end Grad;

      Bq     : constant Real := U1 * Sv - Nn;
      Ga, Gb : Gradient_Array;
      G      : Gradient_Array;
      Seam   : Boolean := False;
      Nt     : constant Note := Range_Note ("tau", Tau, 0.0, Real'Last);
      Ns     : constant Note := Range_Note ("s", S, 0.0, Real'Last);
      Warn   : Note;
   begin
      if Bad_Dev (Tau) or else Bad_Dev (S) then
         return Fail ("std_dev", "must be finite and not negative");
      elsif Bad_Correlation (R) then
         return Fail ("correlation", "must be a valid correlation matrix");
      elsif not Plain.Success then
         return (False, Plain.Fault);
      end if;
      if N_Off /= 0 then
         G := Grad (True);
      else
         declare
            Sq : constant Real := Std_Dev_Of ([Sv, U1], U, R);
         begin
            Ga := Grad (True);
            Gb := Grad (False);
            if Sq = 0.0 or else abs Bq > Two * Sq then
               G := (if Bq <= 0.0 then Ga else Gb);
            else
               Seam := True;
               G :=
                 (if Std_Dev_Of (Ga, U, R) >= Std_Dev_Of (Gb, U, R)
                  then Ga
                  else Gb);
            end if;
         end;
      end if;
      Warn :=
        (if Nt.Kind = Near_Limit
         then Nt
         elsif Ns.Kind = Near_Limit or else Seam
         then (Near_Limit, To_Text ("s"))
         else No_Input);
      return Finish (Plain.Value, G, U, 2, R, Warn);
   end Onoff_Form;

   function Onoff_Profile_B
     (N_On, N_Off : Natural; Tau, S : Measured; R : Correlation := Identity)
      return Measured_Result
   is (Onoff_Form (N_On, N_Off, Tau, S, R, False));

   function Onoff_Q
     (N_On, N_Off : Natural; Tau, S : Measured; R : Correlation := Identity)
      return Measured_Result
   is (Onoff_Form (N_On, N_Off, Tau, S, R, True));
   function Cls_Slopes (N : Natural; B, Cl, S : Real) return Gradient_Array is
      P1 : constant Real := Plain_Pois.Pmf (Plain_Pois.Wide_Count (N), S + B);
      P0 : constant Real := Plain_Pois.Pmf (Plain_Pois.Wide_Count (N), B);
   begin
      return
        [-1.0 + (1.0 - Cl) * P0 / P1,
         Plain_Pois.Cdf (Plain_Pois.Wide_Count (N), B) / P1];
   end Cls_Slopes;

   function Cls_Upper_Limit
     (N : Natural; B, Cl : Measured; R : Correlation := Identity)
      return Measured_Result
   is
      Plain : constant Plain_Count.Result :=
        Plain_Count.Cls_Upper_Limit (N, B.Value, Cl.Value);
      Nb    : constant Note := Range_Note ("b", B, 0.0, Real (Max_Mean));
      Nc    : constant Note := Range_Note ("cl", Cl, 0.0, 1.0);
   begin
      if Bad_Dev (B) or else Bad_Dev (Cl) then
         return Fail ("std_dev", "must be finite and not negative");
      elsif Bad_Correlation (R) then
         return Fail ("correlation", "must be a valid correlation matrix");
      elsif not Plain.Success then
         return (False, Plain.Fault);
      end if;
      return
        Finish
          (Plain.Value,
           Cls_Slopes (N, B.Value, Cl.Value, Plain.Value),
           [B.Std_Dev, Cl.Std_Dev],
           2,
           R,
           (if Nb.Kind = Near_Limit then Nb else Nc));
   end Cls_Upper_Limit;

   --  Binary search gives the first count whose CDF reaches Q. A count
   --  above Max_Count is a sentinel when a probe leaves the usable range.
   function Cls_Count (B, Q : Real) return Natural is
      Lo : Natural := 0;
      Hi : Natural := Max_Count;
   begin
      if Plain_Pois.Cdf (Plain_Pois.Wide_Count (Hi), B) < Q then
         return Max_Count + 1;
      end if;
      while Lo < Hi loop
         declare
            Mid : constant Natural := Lo + (Hi - Lo) / 2;
         begin
            if Plain_Pois.Cdf (Plain_Pois.Wide_Count (Mid), B) < Q then
               Lo := Mid + 1;
            else
               Hi := Mid;
            end if;
         end;
      end loop;
      return Lo;
   end Cls_Count;

   function Cls_Seam (K : Natural; Q, B, Other : Real) return Real is
      Near : Real := B;
      Far  : Real := Other;
   begin
      for I in 1 .. 50 loop
         declare
            Mid : constant Real := (Near + Far) * 0.5;
         begin
            if Cls_Count (Mid, Q) = K then
               Near := Mid;
            else
               Far := Mid;
            end if;
         end;
      end loop;
      return Near;
   end Cls_Seam;

   --  Inspect the other side of one quantile seam, preserving the largest
   --  uncertainty and the largest jump across all background probes.
   procedure Cls_Probe
     (K        : Natural;
      Q        : Real;
      B, Cl    : Measured;
      R        : Correlation;
      Probe    : Real;
      G        : in out Gradient_Array;
      Sd, Step : in out Real;
      Seam     : in out Boolean)
   is
      K1 : Natural;
   begin
      if Probe <= 0.0 or else Probe > Real (Max_Mean) then
         return;
      end if;
      K1 := Cls_Count (Probe, Q);
      if K1 = K or else K1 > Max_Count then
         return;
      end if;
      Seam := True;
      declare
         V    : constant Plain_Count.Result :=
           Plain_Count.Cls_Upper_Limit (K1, B.Value, Cl.Value);
         Edge : constant Real := Cls_Seam (K, Q, B.Value, Probe);
         A    : constant Plain_Count.Result :=
           Plain_Count.Cls_Upper_Limit (K, Edge, Cl.Value);
         C    : constant Plain_Count.Result :=
           Plain_Count.Cls_Upper_Limit (K1, Edge, Cl.Value);
      begin
         if not V.Success or else not A.Success or else not C.Success then
            Step := Real'Last;
            return;
         end if;
         declare
            G1 : constant Gradient_Array :=
              Cls_Slopes (K1, B.Value, Cl.Value, V.Value);
            S1 : constant Real := Std_Dev_Of (G1, [B.Std_Dev, Cl.Std_Dev], R);
         begin
            if S1 > Sd then
               Sd := S1;
               G := G1;
            end if;
            Step := Real'Max (Step, abs (A.Value - C.Value));
         end;
      end;
   end Cls_Probe;

   function Cls_Band
     (Value, Q : Real; B, Cl : Measured; R : Correlation; W : Note)
      return Output
   is
      K    : constant Natural := Cls_Count (B.Value, Q);
      G    : Gradient_Array := Cls_Slopes (K, B.Value, Cl.Value, Value);
      Devs : constant Gradient_Array := [B.Std_Dev, Cl.Std_Dev];
      Sd   : Real := Std_Dev_Of (G, Devs, R);
      Step : Real := 0.0;
      Seam : Boolean := False;
      N    : Note := W;
   begin
      if B.Std_Dev > 0.0 then
         Cls_Probe
           (K, Q, B, Cl, R, B.Value - 2.0 * B.Std_Dev, G, Sd, Step, Seam);
         Cls_Probe
           (K, Q, B, Cl, R, B.Value + 2.0 * B.Std_Dev, G, Sd, Step, Seam);
      end if;
      if Seam then
         if Step > 0.01 * Sd then
            return (Available => False);
         end if;
         if Sd > 0.0 then
            for X of G loop
               X := X * ((Sd + Step) / Sd);
            end loop;
         end if;
         N := (Near_Limit, To_Text ("b"));
      end if;
      declare
         V : constant Measured_Result := Finish (Value, G, Devs, 2, R, N);
      begin
         return
           (if V.Success
            then (True, V.Value, V.Std_Dev, V.Note, V.Gradient)
            else (Available => False));
      end;
   end Cls_Band;

   function Cls_Expected_Limits
     (B, Cl : Measured; R : Correlation := Identity) return Bands_Result
   is
      Plain : constant Plain_Count.Bands_Result :=
        Plain_Count.Cls_Expected_Limits (B.Value, Cl.Value);
      Q     : constant Plain_Count.Bands :=
        [Plain_Normal.Normal_Cdf (-2.0).Value,
         Plain_Normal.Normal_Cdf (-1.0).Value,
         0.5,
         Plain_Normal.Normal_Cdf (1.0).Value,
         Plain_Normal.Normal_Cdf (2.0).Value];
      Nb    : constant Note := Range_Note ("b", B, 0.0, Real (Max_Mean));
      Nc    : constant Note := Range_Note ("cl", Cl, 0.0, 1.0);
      Items : Output_Bands;
   begin
      if Bad_Dev (B) or else Bad_Dev (Cl) then
         return
           (False, Invalid ("std_dev", "must be finite and not negative"));
      elsif Bad_Correlation (R) then
         return (False, Invalid ("correlation", "invalid correlation matrix"));
      elsif not Plain.Success then
         return (False, Plain.Fault);
      end if;
      for I in Items'Range loop
         Items (I) :=
           Cls_Band
             (Plain.Value (I),
              Q (I),
              B,
              Cl,
              R,
              (if Nb.Kind = Near_Limit then Nb else Nc));
      end loop;
      return (True, Items);
   end Cls_Expected_Limits;
end Ricemath_Phys_Stats.Uncertain;
