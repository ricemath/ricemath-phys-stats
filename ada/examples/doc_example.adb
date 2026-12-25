with Ada.Long_Float_Text_IO;
with Ada.Strings.Fixed;
with Ricemath_Phys_Stats;
with Ricemath_Phys_Stats.Asimov;
with Ricemath_Phys_Stats.Counting;
with Ricemath_Phys_Stats.Fraction;
with Ricemath_Phys_Stats.Limits;
with Ricemath_Phys_Stats.Normal;
with Ricemath_Phys_Stats.Z_Bi_Fc_Gauss;

package body Doc_Example is

   package Asimov is new Ricemath_Phys_Stats.Asimov (Long_Float);
   package Counting is new Ricemath_Phys_Stats.Counting (Long_Float);
   package Fraction is new Ricemath_Phys_Stats.Fraction (Long_Float);
   package Limits is new Ricemath_Phys_Stats.Limits (Long_Float);
   package Normal is new Ricemath_Phys_Stats.Normal (Long_Float);
   package Zbi is new Ricemath_Phys_Stats.Z_Bi_Fc_Gauss (Long_Float);

   LF : constant Character := ASCII.LF;

   function Num (X : Long_Float) return String is
      Buffer : String (1 .. 24);
   begin
      Ada.Long_Float_Text_IO.Put (Buffer, X, Aft => 6, Exp => 0);
      return Ada.Strings.Fixed.Trim (Buffer, Ada.Strings.Both);
   end Num;

   function Run return String is
      Z    : constant Asimov.Result := Asimov.Asimov_Discovery_Z (5.0, 2.0);
      U    : constant Limits.Result := Limits.Upper_Limit (3, 0.9);
      D    : constant Counting.Pair_Result :=
        Counting.Discovery_P_Value (10, 3.0);
      F    : constant Fraction.Interval_Result :=
        Fraction.Fraction_Interval_Wilson (0, 5, 0.683);
      B    : constant Zbi.Result := Zbi.Onoff_Z_Bi (10, 3, 0.5);
      G    : constant Zbi.Pair_Result := Zbi.Fc_Gauss_Interval (1.0, 0.9);
      Bad  : constant Normal.Result := Normal.Z_From_P (1.5);
      Text : constant String :=
        (if Z.Success then "Z = " & Num (Z.Value) & LF else "")
        & (if U.Success then "upper limit = " & Num (U.Value) & LF else "")
        & (if D.Success
           then "p = " & Num (D.Value (1)) & ", Z = " & Num (D.Value (2)) & LF
           else "")
        & (if F.Success
           then
             "fraction interval = "
             & Num (F.Value.Low)
             & " to "
             & Num (F.Value.High)
             & LF
           else "")
        & (if B.Success then "binomial Z = " & Num (B.Value) & LF else "")
        & (if G.Success
           then
             "Feldman-Cousins interval = "
             & Num (G.Value (1))
             & " to "
             & Num (G.Value (2))
             & LF
           else "");
   begin
      if Bad.Success then
         return Text;
      end if;
      return Text & "error: " & Ricemath_Phys_Stats.Display (Bad.Fault) & LF;
   end Run;

end Doc_Example;
