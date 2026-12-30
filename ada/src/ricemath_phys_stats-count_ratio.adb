with Ricemath_Phys_Stats.Checks;
with Ricemath_Phys_Stats.Float_Ops;
with Ricemath_Phys_Stats.Fraction;

package body Ricemath_Phys_Stats.Count_Ratio
  with SPARK_Mode => Off
is
   package Chk is new Ricemath_Phys_Stats.Checks (Real);
   package Frac is new Ricemath_Phys_Stats.Fraction (Real);
   package Ops is new Ricemath_Phys_Stats.Float_Ops (Real);

   function Bad (E : Error) return Ratio_Result
   is (False, E);

   --  A fraction limit P of 1 or more has no ratio.
   function Has_Ratio (P : Real) return Boolean
   is (P < 1.0);

   function Ratio_Of (P, Scale : Real) return Real
   is (P / (1.0 - P) * Scale);

   function Count_Ratio_Interval
     (A, B                   : Natural;
      Exposure_A, Exposure_B : Real;
      Cl                     : Real;
      Method                 : Ratio_Method) return Ratio_Result
   is
      V     : Chk.Verdict := Chk.Check_Positive ("exposure_a", Exposure_A);
      Iv    : Frac.Interval_Result;
      Scale : Real;
      Low   : Real;
   begin
      if V.Ok then
         V := Chk.Check_Positive ("exposure_b", Exposure_B);
      end if;
      if V.Ok then
         V := Chk.Check_Count ("a", A);
      end if;
      if V.Ok then
         V := Chk.Check_Count ("b", B);
      end if;
      if V.Ok and then A = 0 and then B = 0 then
         V :=
           (Ok => False, Fault => Invalid ("a", "a and b must not both be 0"));
      end if;
      if V.Ok then
         V := Chk.Check_Level ("cl", Cl);
      end if;
      if not V.Ok then
         return Bad (V.Fault);
      end if;
      case Method.Kind is
         when Exact  =>
            Iv := Frac.Fraction_Interval_Exact (A, A + B, Cl);

         when Wilson =>
            Iv := Frac.Fraction_Interval_Wilson (A, A + B, Cl);

         when Bayes  =>
            Iv :=
              Frac.Fraction_Interval_Bayes
                (A, A + B, Cl, Method.Prior_A, Method.Prior_B);
      end case;
      if not Iv.Success then
         return Bad (Iv.Fault);
      end if;
      Scale := Exposure_B / Exposure_A;
      if not Ops.Is_Finite (Scale) or else Scale <= 0.0 then
         return
           Bad (Invalid ("exposure_b", "ratio of the exposures out of range"));
      end if;
      Low :=
        (if Has_Ratio (Iv.Value.Low)
         then Ratio_Of (Iv.Value.Low, Scale)
         else 0.0);
      if not Ops.Is_Finite (Low) then
         return
           Bad (Invalid ("exposure_b", "ratio of the exposures out of range"));
      end if;
      if Has_Ratio (Iv.Value.High) then
         if not Ops.Is_Finite (Ratio_Of (Iv.Value.High, Scale)) then
            return
              Bad
                (Invalid
                   ("exposure_b", "ratio of the exposures out of range"));
         end if;
         return
           (True,
            (Has_High => True,
             Low      => Low,
             High     => Ratio_Of (Iv.Value.High, Scale)));
      end if;
      return (True, (Has_High => False, Low => Low));
   end Count_Ratio_Interval;

   function Hardness_Ratio_Interval
     (Hard, Soft                   : Natural;
      Exposure_Hard, Exposure_Soft : Real;
      Cl                           : Real;
      Method                       : Ratio_Method) return Hardness_Result
   is
      V      : Chk.Verdict :=
        Chk.Check_Positive ("exposure_hard", Exposure_Hard);
      R      : Ratio_Result;
      Lo, Hi : Real;
   begin
      if V.Ok then
         V := Chk.Check_Positive ("exposure_soft", Exposure_Soft);
      end if;
      if not V.Ok then
         return (False, V.Fault);
      end if;
      R :=
        Count_Ratio_Interval
          (Hard, Soft, Exposure_Hard, Exposure_Soft, Cl, Method);
      if not R.Success then
         return (False, R.Fault);
      end if;
      Lo := Real'Max ((R.Value.Low - 1.0) / (R.Value.Low + 1.0), -1.0);
      Hi :=
        (if R.Value.Has_High
         then Real'Min ((R.Value.High - 1.0) / (R.Value.High + 1.0), 1.0)
         else 1.0);
      return (True, (Low => Lo, High => Hi));
   end Hardness_Ratio_Interval;
end Ricemath_Phys_Stats.Count_Ratio;
