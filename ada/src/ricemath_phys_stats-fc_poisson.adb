with Ricemath_Phys_Stats.Checks;

package body Ricemath_Phys_Stats.Fc_Poisson
  with SPARK_Mode => Off
is
   package C is new Ricemath_Phys_Stats.Checks (Real);

   --  The largest count k <= Max_Mean with Real (k) <= Mean (mean > 0).
   function Count_Floor (Mean : Real) return Wide_Count is
      Lo : Wide_Count := 0;
      Hi : Wide_Count := Max_Mean;
   begin
      while Hi - Lo > 1 loop
         declare
            Mid : constant Wide_Count := Lo + (Hi - Lo) / 2;
         begin
            if Real (Mid) <= Mean then
               Lo := Mid;
            else
               Hi := Mid;
            end if;
         end;
      end loop;
      return (if Real (Hi) <= Mean then Hi else Lo);
   end Count_Floor;

   --  R(k) = P(k; mean) / P(k; max(k, b)).
   function Rank (K : Wide_Count; Mean, B : Real) return Real
   is (P.Pmf (K, Mean) / P.Pmf (K, Real'Max (Real (K), B)));

   function Accept (Mu, B, Cl : Real) return Count_Pair is
      Mean : constant Real := Mu + B;
   begin
      if Mean <= 0.0 then
         return [0, 0];
      end if;
      declare
         K0    : constant Wide_Count := Count_Floor (Mean);
         Above : constant Wide_Count := K0 + 1;
         Start : constant Wide_Count :=
           (if Rank (K0, Mean, B) >= Rank (Above, Mean, B)
            then K0
            else Above);
         Left  : Wide_Count := Start;
         Right : Wide_Count := Start;
         Sum   : Real := P.Pmf (Start, Mean);
      begin
         while Sum < Cl loop
            exit when Right = Wide_Count'Last;
            declare
               Nxt  : constant Wide_Count := Right + 1;
               Take : constant Boolean :=
                 Left > 0
                 and then Rank (Left - 1, Mean, B) >= Rank (Nxt, Mean, B);
            begin
               if Take then
                  Left := Left - 1;
                  Sum := Sum + P.Pmf (Left, Mean);
               else
                  Right := Nxt;
                  Sum := Sum + P.Pmf (Right, Mean);
               end if;
            end;
         end loop;
         return [Left, Right];
      end;
   end Accept;

   function Fc_Acceptance (Mu, B, Cl : Real) return Acceptance_Result is
      V : constant array (1 .. 4) of C.Verdict :=
        [C.Check_Mean ("mu", Mu),
         C.Check_Mean ("b", B),
         C.Check_Mean ("mu", Mu + B),
         C.Check_Level ("cl", Cl)];
   begin
      for X of V loop
         if not X.Ok then
            return (False, X.Fault);
         end if;
      end loop;
      return (True, Accept (Mu, B, Cl));
   end Fc_Acceptance;

   function Fc_Interval
     (N : Natural; B, Cl, Step, Mu_Max : Real) return Interval_Result
   is
      V : constant array (1 .. 5) of C.Verdict :=
        [C.Check_Count ("n", N),
         C.Check_Mean ("b", B),
         C.Check_Level ("cl", Cl),
         C.Check_Positive ("step", Step),
         C.Check_Nonneg ("mu_max", Mu_Max)];
      K, Last, K_Lo, K_Hi : Wide_Count := 0;
      Saw_Grid, Found     : Boolean := False;
   begin
      for X of V loop
         if not X.Ok then
            return (False, X.Fault);
         end if;
      end loop;
      if Mu_Max / Step > Real (Max_Count) then
         return
           (False, Invalid ("step", "mu_max / step must be at most 1e6"));
      end if;
      loop
         declare
            Mu_K : constant Real := Real (K) * Step;
         begin
            exit when Mu_K > Mu_Max;
            Last := K;
            Saw_Grid := True;
            declare
               A : constant Acceptance_Result := Fc_Acceptance (Mu_K, B, Cl);
            begin
               if not A.Success then
                  return (False, A.Fault);
               end if;
               if A.Value (1) <= Wide_Count (N)
                 and then Wide_Count (N) <= A.Value (2)
               then
                  if not Found then
                     K_Lo := K;
                     Found := True;
                  end if;
                  K_Hi := K;
               end if;
            end;
         end;
         exit when K = Wide_Count'Last;
         K := K + 1;
      end loop;
      if not Saw_Grid or else not Found or else K_Hi = Last then
         return (False, No_Value_Error ("the upper end is not below mu_max"));
      end if;
      return (True, [Real (K_Lo) * Step, Real (K_Hi) * Step]);
   end Fc_Interval;
end Ricemath_Phys_Stats.Fc_Poisson;
