with Ricemath_Phys_Stats.Checks;
with Ricemath_Phys_Stats.Float_Ops;

package body Ricemath_Phys_Stats.Cls with SPARK_Mode => Off is
   package Ops is new Ricemath_Phys_Stats.Float_Ops (Real);
   package C is new Ricemath_Phys_Stats.Checks (Real);

   function Fail (V : C.Verdict) return Result is (False, V.Fault);

   function Background_Cdf (N : Natural; B : Real) return Result is
      Clb : constant Real := P.Cdf (P.Wide_Count (N), B);
   begin
      return
        (if Clb < Real'Model_Small
         then
           (False,
            No_Value_Error
              ("the background CDF is below the smallest positive normal"
               & " value"))
         else (True, Clb));
   end Background_Cdf;

   --  Rust solve::root_decreasing: the smallest probe with F <= 0, from
   --  Lo, first upper probe Start; doubling, then at most 4096 bisections.
   function Root_Decreasing
     (F : not null access function (X : Real) return Result;
      Lo, Start : Real) return Result
   is
      function Value (X : Real) return Result is
         V : constant Result := F (X);
      begin
         return
           (if V.Success and then Ops.Is_NaN (V.Value)
            then
              (False,
               No_Value_Error ("the function of the root search is NaN"))
            else V);
      end Value;

      L : Real := Lo;
      H : Real := Start;
      V : Result := Value (L);
   begin
      if not V.Success then
         return V;
      elsif V.Value <= 0.0 then
         return (True, L);
      end if;
      loop
         V := Value (H);
         exit when not V.Success or else V.Value <= 0.0;
         L := H;
         H := H * 2.0;
         if not Ops.Is_Finite (H) then
            return
              (False,
               No_Value_Error ("the root search found no upper end"));
         end if;
      end loop;
      if not V.Success then
         return V;
      end if;
      for K in 1 .. 4096 loop
         declare
            Mid : constant Real := L + (H - L) * 0.5;
         begin
            exit when Mid <= L or else Mid >= H;
            V := Value (Mid);
            if not V.Success then
               return V;
            elsif V.Value > 0.0 then
               L := Mid;
            else
               H := Mid;
            end if;
         end;
      end loop;
      return (True, H);
   end Root_Decreasing;

   function Upper_At (N : Natural; B, Alpha : Real) return Result is
      Clb : constant Result := Background_Cdf (N, B);

      function Probe (S : Real) return Result
      is (True, P.Cdf (P.Wide_Count (N), S + B) / Clb.Value - Alpha);
   begin
      return
        (if Clb.Success
         then Root_Decreasing (Probe'Access, 0.0, Real (N) + 1.0)
         else Clb);
   end Upper_At;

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
         Sb  : constant Real := P.Cdf (P.Wide_Count (N), S + B);
         Clb : constant Result := Background_Cdf (N, B);
      begin
         return
           (if Clb.Success
            then (True, [Sb, Clb.Value, Sb / Clb.Value])
            else (False, Clb.Fault));
      end;
   end Cls_Values;

   function Cls_Upper_Limit (N : Natural; B, Cl : Real) return Result is
      V : constant array (1 .. 3) of C.Verdict :=
        [C.Check_Count ("n", N),
         C.Check_Mean ("b", B),
         C.Check_Level ("cl", Cl)];
   begin
      for X of V loop
         if not X.Ok then
            return Fail (X);
         end if;
      end loop;
      return Upper_At (N, B, 1.0 - Cl);
   end Cls_Upper_Limit;

   function Cls_Expected_Limits (B, Cl : Real) return Quintuple_Result is
      V : constant array (1 .. 3) of C.Verdict :=
        [C.Check_Positive ("b", B),
         C.Check_Mean ("b", B),
         C.Check_Level ("cl", Cl)];
      Alpha  : Real;
      Qs     : Quintuple;
      Limits : Quintuple;
      Z      : constant array (1 .. 5) of Real := [-2.0, -1.0, 0.0, 1.0, 2.0];
   begin
      for X of V loop
         if not X.Ok then
            return (False, X.Fault);
         end if;
      end loop;
      Alpha := 1.0 - Cl;
      for I in Qs'Range loop
         if I = 3 then
            Qs (I) := 0.5;
         else
            declare
               Q : constant Result := P.Gaussian.Normal_Cdf (Z (I));
            begin
               if not Q.Success then
                  return (False, Q.Fault);
               end if;
               Qs (I) := Q.Value;
            end;
         end if;
      end loop;
      for I in Qs'Range loop
         declare
            N : Natural := 0;
            U : Result;
         begin
            while P.Cdf (P.Wide_Count (N), B) < Qs (I) loop
               if N >= Max_Count then
                  return
                    (False,
                     No_Value_Error
                       ("the background quantile count exceeds MAX_COUNT"));
               end if;
               N := N + 1;
            end loop;
            U := Upper_At (N, B, Alpha);
            if not U.Success then
               return (False, U.Fault);
            end if;
            Limits (I) := U.Value;
         end;
      end loop;
      return (True, Limits);
   end Cls_Expected_Limits;
end Ricemath_Phys_Stats.Cls;
