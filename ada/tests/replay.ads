--  Replay helper: the comparison rules of tests/common/mod.rs.
--  Route O: |y - o| <= k * eps * scale (a row with scale 0 must give o exactly).
--  Route X: |y - x| <= k * eps * scale + |x - o|.

package Replay is

   function Route_O
     (Got, Oracle, Eps, Scale, K : Long_Float) return Boolean;

   function Route_X
     (Got, Oracle, Eps, Scale, K, X : Long_Float) return Boolean;

   function Same_Bits (A, B : Long_Float) return Boolean;
   --  True when both have the same IEEE bits.

end Replay;
