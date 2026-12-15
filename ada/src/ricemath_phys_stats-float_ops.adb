with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Phys_Stats.Float_Ops
  with SPARK_Mode => Off
is

   package Elementary is new Ada.Numerics.Generic_Elementary_Functions (Real);

   function Epsilon return Real
   is (Real'Epsilon);

   function From_F64 (C64 : Long_Float) return Real
   is (Real (C64));

   function Twice (X : Real) return Real
   is (X * 2.0)
   with No_Inline;
   --  No_Inline: the compiler must not fold the overflow at compile time.

   function Infinity return Real
   is (Twice (Real'Last));

   function Not_A_Number return Real is
      Inf : constant Real := Infinity;
   begin
      return Inf - Inf;
   end Not_A_Number;

   function Is_NaN (X : Real) return Boolean
   is (not (X <= X));

   function Is_Finite (X : Real) return Boolean
   is (X <= Real'Last and then X >= -Real'Last);

   function Fabs (X : Real) return Real
   is (abs X);

   function Floor (X : Real) return Real is
   begin
      if not Is_Finite (X) then
         return X;
      end if;
      return Real'Floor (X);
   end Floor;

   function Sqrt (X : Real) return Real is
   begin
      if Is_NaN (X) or else X < 0.0 then
         return Not_A_Number;
      elsif X > Real'Last then
         return X;
      end if;
      return Elementary.Sqrt (X);
   end Sqrt;

   function Exp (X : Real) return Real is
   begin
      if Is_NaN (X) then
         return X;
      elsif X > Elementary.Log (Real'Last) then
         return Infinity;
      elsif X < Elementary.Log (Real'Model_Small) then
         return 0.0;
      end if;
      return Elementary.Exp (X);
   end Exp;

   function Ln (X : Real) return Real is
   begin
      if Is_NaN (X) or else X < 0.0 then
         return Not_A_Number;
      elsif X = 0.0 then
         return -Infinity;
      elsif X > Real'Last then
         return X;
      end if;
      return Elementary.Log (X);
   end Ln;

   function Expm1 (X : Real) return Real is
      U : constant Real := Exp (X);
   begin
      if Is_NaN (X) or else U = 1.0 then
         return X;
      elsif U > Real'Last then
         return U;
      elsif U - 1.0 = -1.0 then
         return -1.0;
      end if;
      return (U - 1.0) * X / Elementary.Log (U);
   end Expm1;

   function Ln1p (X : Real) return Real is
      U : constant Real := 1.0 + X;
   begin
      if Is_NaN (X) or else X < -1.0 then
         return Not_A_Number;
      elsif U = 1.0 then
         return X;
      elsif X > Real'Last then
         return X;
      end if;
      return Ln (U) * X / (U - 1.0);
   end Ln1p;

   function Fmin (X, Y : Real) return Real
   is (if X < Y then X else Y);

   function Fmax (X, Y : Real) return Real
   is (if X > Y then X else Y);

end Ricemath_Phys_Stats.Float_Ops;
