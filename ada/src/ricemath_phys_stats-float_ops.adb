with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Phys_Stats.Float_Ops
  with SPARK_Mode => Off
is
   package Elementary is new Ada.Numerics.Generic_Elementary_Functions (Real);

   function Twice (X : Real) return Real is (X * 2.0) with No_Inline;
   --  No_Inline: the compiler must not fold the overflow at compile time.

   function Infinity return Real is (Twice (Real'Last));

   function Not_A_Number return Real is
      Inf : constant Real := Infinity;
   begin
      return Inf - Inf;
   end Not_A_Number;

   function Is_NaN (X : Real) return Boolean is (not (X <= X));

   function Is_Finite (X : Real) return Boolean
   is (X <= Real'Last and then X >= -Real'Last);

   function Floor (X : Real) return Real
   is (if Is_Finite (X) then Real'Floor (X) else X);

   function Sqrt (X : Real) return Real
   is (if Is_NaN (X) or else X < 0.0 then Not_A_Number
       elsif X > Real'Last then X else Elementary.Sqrt (X));

   function Exp (X : Real) return Real
   is (if Is_NaN (X) then X
       elsif X > Elementary.Log (Real'Last) then Infinity
       elsif X < Elementary.Log (Real'Model_Small) then 0.0
       else Elementary.Exp (X));

   function Ln (X : Real) return Real
   is (if Is_NaN (X) or else X < 0.0 then Not_A_Number
       elsif X = 0.0 then -Infinity
       elsif X > Real'Last then X else Elementary.Log (X));

   function Expm1 (X : Real) return Real is
      U : constant Real := Exp (X);
   begin
      if Is_NaN (X) or else U = 1.0 or else U > Real'Last then
         return (if U = 1.0 then X else U);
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
      elsif U = 1.0 or else X > Real'Last then
         return X;
      end if;
      return Ln (U) * X / (U - 1.0);
   end Ln1p;

   function Fmin (X, Y : Real) return Real is (if X < Y then X else Y);
   function Fmax (X, Y : Real) return Real is (if X > Y then X else Y);
end Ricemath_Phys_Stats.Float_Ops;
