--  Float helpers of the Rust Float trait. Math functions come from
--  Ada.Numerics.Generic_Elementary_Functions; no libm source is ported.

generic
   type Real is digits <>;
package Ricemath_Phys_Stats.Float_Ops
  with SPARK_Mode => Off, Pure
--  SPARK_Mode is Off: float arithmetic and NaN values are not provable.
is

   function Epsilon return Real;
   --  Distance from 1.0 to the next value, as the Rust EPSILON.

   function From_F64 (C64 : Long_Float) return Real;
   --  A constant that Rust builds from an f64: Real (C64).

   function Infinity return Real;

   function Not_A_Number return Real;

   function Is_NaN (X : Real) return Boolean;

   function Is_Finite (X : Real) return Boolean;

   function Fabs (X : Real) return Real;

   function Floor (X : Real) return Real;

   function Sqrt (X : Real) return Real;
   --  NaN below 0, as Rust.

   function Exp (X : Real) return Real;
   --  Infinity on overflow, 0.0 on underflow.

   function Expm1 (X : Real) return Real;
   --  exp (X) - 1, exact for small X.

   function Ln (X : Real) return Real;
   --  NaN below 0, minus infinity at 0.

   function Ln1p (X : Real) return Real;
   --  ln (1 + X), exact for small X.

   function Fmin (X, Y : Real) return Real;
   --  An unordered pair or a tie gives Y, as the Rust Float trait.

   function Fmax (X, Y : Real) return Real;

end Ricemath_Phys_Stats.Float_Ops;
