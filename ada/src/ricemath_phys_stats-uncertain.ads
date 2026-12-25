--  Numbers with an uncertainty: same-name overloads that take Measured
--  inputs in plain argument order. Plain calls do not change.
--  SPARK_Mode is Off: IEEE arithmetic includes nonfinite values.

generic
   type Real is digits <>;
package Ricemath_Phys_Stats.Uncertain with SPARK_Mode => Off is
   type Measured is record
      Value   : Real;
      Std_Dev : Real;
   end record;

   --  A value without an uncertainty.
   function Exact (Value : Real) return Measured
   is (Value => Value, Std_Dev => 0.0);

   type Note_Kind is (No_Note, Near_Limit);

   type Note is record
      Kind  : Note_Kind := No_Note;
      Input : Text;
   end record;

   --  Empty for no note, else "near_limit: <input>".
   function Image (N : Note) return String;

   Max_Inputs : constant := 2;

   type Gradient_Array is array (1 .. Max_Inputs) of Real;

   --  Correlation of the inputs; the default is the identity matrix.
   type Correlation is array (1 .. Max_Inputs, 1 .. Max_Inputs) of Real;

   Identity : constant Correlation := [[1.0, 0.0], [0.0, 1.0]];

   type Measured_Result (Success : Boolean := False) is record
      case Success is
         when True =>
            Value    : Real;
            Std_Dev  : Real;
            Note     : Uncertain.Note;
            Count    : Natural range 0 .. Max_Inputs;
            Gradient : Gradient_Array;

         when False =>
            Fault : Error;
      end case;
   end record;

   --  One output of a function with two outputs. Available is False when
   --  the slope of this output is not finite (the other output may stay).
   type Output (Available : Boolean := False) is record
      case Available is
         when True =>
            Value    : Real;
            Std_Dev  : Real;
            Note     : Uncertain.Note;
            Gradient : Gradient_Array;

         when False =>
            null;
      end case;
   end record;

   type Output_Pair is array (1 .. 2) of Output;

   type Pair_Result (Success : Boolean := False) is record
      case Success is
         when True =>
            Items : Output_Pair;

         when False =>
            Fault : Error;
      end case;
   end record;

   --  Standard deviation of a linear combination of the inputs.
   function Std_Dev_Of
     (G, U : Gradient_Array; R : Correlation := Identity) return Real;

   function Normal_Sf (Z : Measured) return Measured_Result;
   function Normal_Cdf (Z : Measured) return Measured_Result;
   function Z_From_P (P : Measured) return Measured_Result;
   function Asimov_Discovery_Z
     (S, B : Measured; R : Correlation := Identity) return Measured_Result;
   function Asimov_Exclusion_Z
     (S, B : Measured; R : Correlation := Identity) return Measured_Result;

   --  Counts stay exact; only real inputs are Measured.
   function Cls_From_Q
     (Q, Q_Asimov : Measured; R : Correlation := Identity)
      return Measured_Result;
   function Li_Ma_Z
     (N_On, N_Off : Natural; Alpha : Measured) return Measured_Result;
   function Lower_Limit (N : Natural; Cl : Measured) return Measured_Result;
   function Upper_Limit (N : Natural; Cl : Measured) return Measured_Result;

   --  Counts stay exact; the mean is Measured.
   function Poisson_Pmf (N : Natural; Mu : Measured) return Measured_Result;
   function Poisson_Cdf (N : Natural; Mu : Measured) return Measured_Result;
   function Poisson_Sf (N : Natural; Mu : Measured) return Measured_Result;

   --  Counts stay exact; Tau and S are Measured. The n_off = 0 corner is a
   --  seam: the side with the larger standard deviation is used and the
   --  result has the near_limit note for s.
   function Onoff_Profile_B
     (N_On, N_Off : Natural; Tau, S : Measured; R : Correlation := Identity)
      return Measured_Result;
   function Onoff_Q
     (N_On, N_Off : Natural; Tau, S : Measured; R : Correlation := Identity)
      return Measured_Result;

   --  Items (1) is p and Items (2) is z. At q = 0 the slope is not finite,
   --  so a nonzero standard deviation makes both outputs unavailable.
   function P_Value_From_Q (Q : Measured) return Pair_Result;

   --  N is exact; Items (1) is p and Items (2) is z. No seam.
   function Discovery_P_Value (N : Natural; B : Measured) return Pair_Result;

   --  Items (1) is p and Items (2) is z. The join at q = mu_over_sigma**2 is
   --  smooth, so there is no seam; at q = 0 the slope is not finite.
   function P_Value_Q_Tilde
     (Q, Mu_Over_Sigma : Measured; R : Correlation := Identity)
      return Pair_Result;

   function Lr_Discovery_Z (N : Natural; B : Measured) return Measured_Result;
   function Sidak_P_Global
     (P_Local, Trials : Measured; R : Correlation := Identity)
      return Measured_Result;
end Ricemath_Phys_Stats.Uncertain;
