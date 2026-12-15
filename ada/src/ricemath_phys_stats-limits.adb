with Ricemath_Phys_Stats.Checks;
with Ricemath_Phys_Stats.Float_Ops;

package body Ricemath_Phys_Stats.Limits
  with SPARK_Mode => Off
is
   package C is new Ricemath_Phys_Stats.Checks (Real);
   package Ops is new Ricemath_Phys_Stats.Float_Ops (Real);

   type Side is (Upper, Lower);

   Nan_Fault : constant String := "the function of the root search is NaN";

   --  Upper: cdf(n, mu) - alpha. Lower: alpha - sf(n, mu). Both fall with mu.
   function Fn (S : Side; N : Natural; Alpha, Mu : Real) return Real
   is (case S is
         when Upper => P.Cdf (P.Wide_Count (N), Mu) - Alpha,
         when Lower => Alpha - P.Sf (P.Wide_Count (N), Mu));

   --  Root of a function that falls with its argument: the smallest probe
   --  with f <= 0 (double the upper end, then halve the bracket).
   function Root (S : Side; N : Natural; Alpha, Start : Real) return Result
   is
      Lo : Real := 0.0;
      Hi : Real := Start;
      F0 : constant Real := Fn (S, N, Alpha, 0.0);
   begin
      if Ops.Is_NaN (F0) then
         return (False, No_Value_Error (Nan_Fault));
      elsif F0 <= 0.0 then
         return (True, 0.0);
      end if;
      loop
         declare
            F : constant Real := Fn (S, N, Alpha, Hi);
         begin
            if Ops.Is_NaN (F) then
               return (False, No_Value_Error (Nan_Fault));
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
            F   : Real;
         begin
            exit when Mid <= Lo or else Mid >= Hi;
            F := Fn (S, N, Alpha, Mid);
            if Ops.Is_NaN (F) then
               return (False, No_Value_Error (Nan_Fault));
            end if;
            if F > 0.0 then
               Lo := Mid;
            else
               Hi := Mid;
            end if;
         end;
      end loop;
      return (True, Hi);
   end Root;

   function Upper_At (N : Natural; Alpha : Real) return Result
   is (Root (Upper, N, Alpha, Real (N) + 1.0));

   function Lower_At (N : Natural; Alpha : Real) return Result
   is (if N = 0 then (True, 0.0) else Root (Lower, N, Alpha, Real (N)));

   function Check (N : Natural; Cl : Real) return C.Verdict is
      V : constant C.Verdict := C.Check_Count ("n", N);
   begin
      return (if V.Ok then C.Check_Level ("cl", Cl) else V);
   end Check;

   function Upper_Limit (N : Natural; Cl : Real) return Result is
      V : constant C.Verdict := Check (N, Cl);
   begin
      return (if V.Ok then Upper_At (N, 1.0 - Cl) else (False, V.Fault));
   end Upper_Limit;

   function Lower_Limit (N : Natural; Cl : Real) return Result is
      V : constant C.Verdict := Check (N, Cl);
   begin
      return (if V.Ok then Lower_At (N, 1.0 - Cl) else (False, V.Fault));
   end Lower_Limit;

   function Central_Interval (N : Natural; Cl : Real) return Pair_Result is
      V : constant C.Verdict := Check (N, Cl);
   begin
      if not V.Ok then
         return (False, V.Fault);
      end if;
      declare
         Alpha : constant Real := (1.0 - Cl) * 0.5;
         Lo    : constant Result := Lower_At (N, Alpha);
      begin
         if not Lo.Success then
            return (False, Lo.Fault);
         end if;
         declare
            Up : constant Result := Upper_At (N, Alpha);
         begin
            return
              (if Up.Success
               then (True, [Lo.Value, Up.Value])
               else (False, Up.Fault));
         end;
      end;
   end Central_Interval;
end Ricemath_Phys_Stats.Limits;
