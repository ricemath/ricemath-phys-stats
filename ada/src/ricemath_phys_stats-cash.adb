with Ricemath_Phys_Stats.Checks;
with Ricemath_Phys_Stats.Float_Ops;
with Ricemath_Phys_Stats.Poisson;

package body Ricemath_Phys_Stats.Cash
  with SPARK_Mode => Off
is
   package Ops is new Ricemath_Phys_Stats.Float_Ops (Real);
   package Chk is new Ricemath_Phys_Stats.Checks (Real);
   package Pois is new Ricemath_Phys_Stats.Poisson (Real);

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

   function Zero_Model return Result
   is (False,
       No_Value_Error ("the model is 0 in a bin with a positive count"));

   function Term (N : Natural; M : Real) return Result
   is (if N = 0
       then (True, 2.0 * M)
       elsif M <= 0.0
       then Zero_Model
       else (True, 2.0 * (M * H ((Real (N) - M) / M))));

   --  Input checks shared by Cash and Cstat; Ok is False with the fault.
   function Check_Bin (N : Natural; M : Real) return Chk.Verdict is
      Vn : constant Chk.Verdict := Chk.Check_Count ("counts", N);
   begin
      return (if Vn.Ok then Chk.Check_Mean ("model", M) else Vn);
   end Check_Bin;

   function Check_Lengths
     (Counts : Count_Array; Model : Real_Array) return Chk.Verdict
   is (if Counts'Length = 0
       then
         (Ok    => False,
          Fault => Invalid ("counts", "must have at least 1 element"))
       elsif Counts'Length /= Model'Length
       then
         (Ok    => False,
          Fault => Invalid ("model", "must have the length of counts"))
       else (Ok => True));

   function Cash (Counts : Count_Array; Model : Real_Array) return Result is
      V   : Chk.Verdict := Check_Lengths (Counts, Model);
      Sum : Real := 0.0;
      N   : Natural;
      M   : Real;
   begin
      if not V.Ok then
         return (False, V.Fault);
      end if;
      for I in Counts'Range loop
         N := Counts (I);
         M := Model (Model'First + (I - Counts'First));
         V := Check_Bin (N, M);
         if not V.Ok then
            return (False, V.Fault);
         elsif N = 0 then
            Sum := Sum + M;
         elsif M <= 0.0 then
            return Zero_Model;
         else
            Sum := Sum + (M - Real (N) * Ops.Ln (M));
         end if;
      end loop;
      return Finite (2.0 * Sum);
   end Cash;

   function Cstat (Counts : Count_Array; Model : Real_Array) return Result is
      V   : Chk.Verdict := Check_Lengths (Counts, Model);
      Sum : Real := 0.0;
      N   : Natural;
      M   : Real;
      T   : Result;
   begin
      if not V.Ok then
         return (False, V.Fault);
      end if;
      for I in Counts'Range loop
         N := Counts (I);
         M := Model (Model'First + (I - Counts'First));
         V := Check_Bin (N, M);
         if not V.Ok then
            return (False, V.Fault);
         elsif N > 0 or else M > 0.0 then
            T := Term (N, M);
            if not T.Success then
               return T;
            end if;
            Sum := Sum + T.Value;
         end if;
      end loop;
      return Finite (Sum);
   end Cstat;

   function Cstat_Expected (Model : Real_Array) return Moments_Result is
      Mean_Sum                      : Real := 0.0;
      Var_Sum                       : Real := 0.0;
      V                             : Chk.Verdict;
      Width, Lo, Hi, Mean, Var, Dev : Real;
      T                             : Result;
      N                             : Natural;
   begin
      if Model'Length = 0 then
         return (False, Invalid ("model", "must have at least 1 element"));
      end if;
      for M of Model loop
         V := Chk.Check_Positive ("model", M);
         if not V.Ok then
            return (False, V.Fault);
         elsif M > 900_000.0 then
            return (False, Invalid ("model", "must be at most 900000"));
         end if;
         Width := 12.0 * Ops.Sqrt (M);
         Lo := M - Width;
         Hi := (M + Width) + 40.0;
         Mean := 0.0;
         N := 0;
         while Real (N) <= Hi and then N <= Max_Count loop
            if Real (N) >= Lo then
               T := Term (N, M);
               if not T.Success then
                  return (False, T.Fault);
               end if;
               Mean := Mean + Pois.Pmf (Pois.Wide_Count (N), M) * T.Value;
            end if;
            N := N + 1;
         end loop;
         Var := 0.0;
         N := 0;
         while Real (N) <= Hi and then N <= Max_Count loop
            if Real (N) >= Lo then
               T := Term (N, M);
               if not T.Success then
                  return (False, T.Fault);
               end if;
               Dev := T.Value - Mean;
               Var := Var + Pois.Pmf (Pois.Wide_Count (N), M) * (Dev * Dev);
            end if;
            N := N + 1;
         end loop;
         Mean_Sum := Mean_Sum + Mean;
         Var_Sum := Var_Sum + Var;
      end loop;
      if not Ops.Is_Finite (Mean_Sum) or else not Ops.Is_Finite (Var_Sum) then
         return (False, No_Value_Error ("the result is not finite"));
      end if;
      return (True, (Mean_Sum, Var_Sum));
   end Cstat_Expected;

   function Wstat
     (On_Counts, Off_Counts : Count_Array;
      Tau                   : Real;
      Model_Signal          : Real_Array) return Result
   is
      Sum : Real := 0.0;
      Q   : Result;
   begin
      if On_Counts'Length = 0 then
         return (False, Invalid ("on_counts", "must have at least 1 element"));
      elsif Off_Counts'Length /= On_Counts'Length then
         return
           (False,
            Invalid ("off_counts", "must have the length of on_counts"));
      elsif Model_Signal'Length /= On_Counts'Length then
         return
           (False,
            Invalid ("model_signal", "must have the length of on_counts"));
      end if;
      for I in On_Counts'Range loop
         Q :=
           On_Off.Onoff_Q
             (On_Counts (I),
              Off_Counts (Off_Counts'First + (I - On_Counts'First)),
              Tau,
              Model_Signal (Model_Signal'First + (I - On_Counts'First)));
         if not Q.Success then
            return Q;
         end if;
         Sum := Sum + Q.Value;
      end loop;
      return Finite (Sum);
   end Wstat;
end Ricemath_Phys_Stats.Cash;
