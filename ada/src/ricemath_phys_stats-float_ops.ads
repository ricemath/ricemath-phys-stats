--  Float helpers of the Rust Float trait, built on
--  Ada.Numerics.Generic_Elementary_Functions. No libm source is ported.
generic
   type Real is digits <>;
package Ricemath_Phys_Stats.Float_Ops
  with SPARK_Mode => Off, Pure
--  SPARK_Mode is Off: float arithmetic and NaN values are not provable.
is
   function Infinity return Real;
   function Not_A_Number return Real;
   function Is_NaN (X : Real) return Boolean;
   function Is_Finite (X : Real) return Boolean;
   function Floor (X : Real) return Real;
   function Sqrt (X : Real) return Real;   --  NaN below 0, as Rust.
   function Exp (X : Real) return Real;    --  Inf on overflow, 0 on underflow.
   function Expm1 (X : Real) return Real;  --  Exact for small X.
   function Ln (X : Real) return Real;     --  NaN below 0, -Inf at 0.
   function Ln1p (X : Real) return Real;   --  Exact for small X.
   function Fmin (X, Y : Real) return Real;  --  A tie or NaN gives Y.
   function Fmax (X, Y : Real) return Real;
end Ricemath_Phys_Stats.Float_Ops;
