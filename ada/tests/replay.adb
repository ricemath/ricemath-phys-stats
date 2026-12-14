with Fixture;

package body Replay is

   function Is_Nan (X : Long_Float) return Boolean is
   begin
      return not (X <= X) and then not (X > X);
   end Is_Nan;

   function Distance (A, B : Long_Float) return Long_Float is
      D : constant Long_Float := A - B;
   begin
      return (if D < 0.0 then -D else D);
   end Distance;

   function Route_O
     (Got, Oracle, Eps, Scale, K : Long_Float) return Boolean
   is
      Err : constant Long_Float := Distance (Got, Oracle);
   begin
      return not Is_Nan (Err) and then Err <= K * (Eps * Scale);
   end Route_O;

   function Route_X
     (Got, Oracle, Eps, Scale, K, X : Long_Float) return Boolean
   is
      Dx : constant Long_Float := Distance (Got, X);
   begin
      return
        not Is_Nan (Dx)
        and then Dx <= K * (Eps * Scale) + Distance (X, Oracle);
   end Route_X;

   function Same_Bits (A, B : Long_Float) return Boolean is
   begin
      return Fixture.Bits (A) = Fixture.Bits (B);
   end Same_Bits;

end Replay;
