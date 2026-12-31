with Ricemath_Phys_Stats.Checks;
with Ricemath_Phys_Stats.Float_Ops;

package body Ricemath_Phys_Stats.Counting
  with SPARK_Mode => Off
is
   package Ops is new Ricemath_Phys_Stats.Float_Ops (Real);
   package C is new Ricemath_Phys_Stats.Checks (Real);

   --  g(x) = ln(1+x) - x; the series of -x^k/k for |x| <= 1/2.
   function G (X : Real) return Real is
   begin
      if abs X <= 0.5 then
         declare
            Q  : constant Real := -X;
            Pw : Real := Q * Q;
            S  : Real := -(Pw / 2.0);
            T  : Real;
         begin
            for K in 3 .. 200 loop
               Pw := Pw * Q;
               T := Pw / Real (K);
               S := S - T;
               exit when abs T <= abs S * Real'Model_Epsilon;
            end loop;
            return S;
         end;
      end if;
      return Ops.Ln1p (X) - X;
   end G;

   --  h(x) = (1+x) ln(1+x) - x, without cancellation near 0.
   function H (X : Real) return Real
   is (if X <= -1.0
       then 1.0
       elsif abs X <= 0.5
       then X * X + (1.0 + X) * G (X)
       else (1.0 + X) * Ops.Ln1p (X) - X);

   function Discovery_P_Value (N : Natural; B : Real) return Pair_Result is
      V : constant array (1 .. 2) of C.Verdict :=
        [C.Check_Positive ("b", B), C.Check_Mean ("b", B)];
   begin
      if N < 1 then
         return (False, Invalid ("n", "must be at least 1"));
      elsif N > Max_Count then
         return (False, Invalid ("n", "must be at most 1e6"));
      end if;
      for X of V loop
         if not X.Ok then
            return (False, X.Fault);
         end if;
      end loop;
      declare
         Pv : constant Real := P.Sf (P.Wide_Count (N), B);
      begin
         if Pv < Real'Model_Small or else Pv >= 1.0 then
            return
              (False,
               No_Value_Error
                 ("the p-value is below the smallest normal value or not"
                  & " below 1"));
         end if;
         declare
            Z : constant Result := P.Gaussian.Z_From_P (Pv);
         begin
            return
              (if Z.Success then (True, [Pv, Z.Value]) else (False, Z.Fault));
         end;
      end;
   end Discovery_P_Value;

   function Lr_Discovery_Z (N : Natural; B : Real) return Result is
      V : constant array (1 .. 3) of C.Verdict :=
        [C.Check_Count ("n", N),
         C.Check_Positive ("b", B),
         C.Check_Mean ("b", B)];
   begin
      for X of V loop
         if not X.Ok then
            return (False, X.Fault);
         end if;
      end loop;
      if N = 0 then
         return (True, -Ops.Sqrt (2.0 * B));
      end if;
      declare
         X : constant Real := (Real (N) - B) / B;
         Z : Real;
      begin
         if not Ops.Is_Finite (X) then
            return (False, No_Value_Error ("the excess ratio is not finite"));
         end if;
         Z := Ops.Sqrt (2.0 * (B * H (X)));
         if not Ops.Is_Finite (Z) then
            return
              (False,
               No_Value_Error
                 ("the likelihood-ratio significance is not finite"));
         end if;
         return (True, (if X < 0.0 then -Z else Z));
      end;
   end Lr_Discovery_Z;

   function Discovery_Count (B, Z : Real) return Count_Result is
      V : constant array (1 .. 3) of C.Verdict :=
        [C.Check_Positive ("b", B),
         C.Check_Mean ("b", B),
         C.Check_Positive ("z", Z)];
   begin
      for X of V loop
         if not X.Ok then
            return (False, X.Fault);
         end if;
      end loop;
      declare
         P0 : constant Real := P.Gaussian.Normal_Sf (Z).Value;
         Hi : Natural := 1;
         Lo : Natural := 0;
      begin
         while P.Sf (P.Wide_Count (Hi), B) > P0 loop
            Lo := Hi;
            Hi := Hi * 2;
            if Hi > Max_Count then
               return
                 (False, No_Value_Error ("the discovery count passes 1e6"));
            end if;
         end loop;
         while Hi - Lo > 1 loop
            declare
               Mid : constant Natural := Lo + (Hi - Lo) / 2;
            begin
               if P.Sf (P.Wide_Count (Mid), B) <= P0 then
                  Hi := Mid;
               else
                  Lo := Mid;
               end if;
            end;
         end loop;
         return (True, Hi);
      end;
   end Discovery_Count;
   function Cls_Values (N : Natural; S, B : Real) return Triple_Result is
      V : constant array (1 .. 4) of C.Verdict :=
        [C.Check_Count ("n", N),
         C.Check_Nonneg ("s", S),
         C.Check_Mean ("b", B),
         C.Check_Mean ("s", S + B)];
   begin
      for X of V loop
         if not X.Ok then
            return (False, X.Fault);
         end if;
      end loop;
      declare
         Sb : constant Real := P.Cdf (P.Wide_Count (N), S + B);
         Bg : constant Real := P.Cdf (P.Wide_Count (N), B);
      begin
         if Bg < Real'Model_Small then
            return
              (False,
               No_Value_Error
                 ("the background CDF is below the smallest positive normal"
                  & " value"));
         end if;
         return (True, [Sb, Bg, Sb / Bg]);
      end;
   end Cls_Values;

   function Cls_Upper_Limit (N : Natural; B, Cl : Real) return Result is
      V  : constant array (1 .. 3) of C.Verdict :=
        [C.Check_Count ("n", N),
         C.Check_Mean ("b", B),
         C.Check_Level ("cl", Cl)];
      Bg : Real;
      Lo : Real := 0.0;
      Hi : Real := Real (N) + 1.0;

      function Fn (S : Real) return Real
      is (P.Cdf (P.Wide_Count (N), S + B) / Bg - (1.0 - Cl));
   begin
      for X of V loop
         if not X.Ok then
            return (False, X.Fault);
         end if;
      end loop;
      Bg := P.Cdf (P.Wide_Count (N), B);
      if Bg < Real'Model_Small then
         return
           (False,
            No_Value_Error
              ("the background CDF is below the smallest positive normal"
               & " value"));
      end if;
      loop
         declare
            F : constant Real := Fn (Hi);
         begin
            if Ops.Is_NaN (F) then
               return
                 (False,
                  No_Value_Error ("the function of the root search is NaN"));
            end if;
            exit when F <= 0.0;
         end;
         Lo := Hi;
         Hi := Hi * 2.0;
         if not Ops.Is_Finite (Hi) then
            return
              (False, No_Value_Error ("the root search found no upper end"));
         end if;
      end loop;
      for I in 1 .. 4096 loop
         declare
            Mid : constant Real := Lo + (Hi - Lo) * 0.5;
         begin
            exit when Mid <= Lo or else Mid >= Hi;
            if Fn (Mid) > 0.0 then
               Lo := Mid;
            else
               Hi := Mid;
            end if;
         end;
      end loop;
      return (True, Hi);
   end Cls_Upper_Limit;

   function Cls_Expected_Limits (B, Cl : Real) return Bands_Result is
      V      : constant array (1 .. 3) of C.Verdict :=
        [C.Check_Positive ("b", B),
         C.Check_Mean ("b", B),
         C.Check_Level ("cl", Cl)];
      Q      : constant Bands :=
        [P.Gaussian.Normal_Cdf (-2.0).Value,
         P.Gaussian.Normal_Cdf (-1.0).Value,
         0.5,
         P.Gaussian.Normal_Cdf (1.0).Value,
         P.Gaussian.Normal_Cdf (2.0).Value];
      Values : Bands;
   begin
      for X of V loop
         if not X.Ok then
            return (False, X.Fault);
         end if;
      end loop;
      for I in Q'Range loop
         declare
            Lo : Natural := 0;
            Hi : Natural := Max_Count;
         begin
            if P.Cdf (P.Wide_Count (Hi), B) < Q (I) then
               return
                 (False,
                  No_Value_Error
                    ("the background quantile count exceeds MAX_COUNT"));
            end if;
            while Lo < Hi loop
               declare
                  Mid : constant Natural := Lo + (Hi - Lo) / 2;
               begin
                  if P.Cdf (P.Wide_Count (Mid), B) < Q (I) then
                     Lo := Mid + 1;
                  else
                     Hi := Mid;
                  end if;
               end;
            end loop;
            declare
               R : constant Result := Cls_Upper_Limit (Lo, B, Cl);
            begin
               if not R.Success then
                  return (False, R.Fault);
               end if;
               Values (I) := R.Value;
            end;
         end;
      end loop;
      return (True, Values);
   end Cls_Expected_Limits;

end Ricemath_Phys_Stats.Counting;
