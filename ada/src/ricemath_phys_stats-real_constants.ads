--  The public constants as values of the float type.

generic
   type Real is digits <>;
package Ricemath_Phys_Stats.Real_Constants with
    SPARK_Mode => Off  --  Float type is generic; proof needs no float here.
is

   Max_Count_Value : constant Real := Real (Max_Count);
   Max_Mean_Value  : constant Real := Real (Max_Mean);

end Ricemath_Phys_Stats.Real_Constants;
