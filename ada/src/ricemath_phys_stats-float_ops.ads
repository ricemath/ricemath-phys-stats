--  Float helpers of the Rust Float trait, built on
--  Ada.Numerics.Generic_Elementary_Functions. No libm source is ported.
--  SPARK_Mode is Off: float arithmetic and NaN values are not provable.

generic
   type Real is digits <>;

package Ricemath_Phys_Stats.Float_Ops
is
   pragma SPARK_Mode (Off);
   pragma Pure;

   function Infinity return Real;

   function Not_A_Number return Real;

   function Is_NaN (X : Real) return Boolean;

   function Is_Finite (X : Real) return Boolean;

   function Floor (X : Real) return Real;

   function Sqrt (X : Real) return Real;

   function Exp (X : Real) return Real;

   function Expm1 (X : Real) return Real;

   function Ln (X : Real) return Real;

   function Ln1p (X : Real) return Real;

end Ricemath_Phys_Stats.Float_Ops;
