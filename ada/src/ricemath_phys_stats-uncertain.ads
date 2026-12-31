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

   --  Functions with three real inputs use these types; the two-input types
   --  above do not change.
   type Gradient_Array_3 is array (1 .. 3) of Real;
   type Correlation_3 is array (1 .. 3, 1 .. 3) of Real;
   Identity_3 : constant Correlation_3 :=
     [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

   type Measured_Result_3 (Success : Boolean := False) is record
      case Success is
         when True =>
            Value    : Real;
            Std_Dev  : Real;
            Note     : Uncertain.Note;
            Gradient : Gradient_Array_3;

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

   --  Garwood interval for N events; Items (1) is the lower and Items (2)
   --  the upper limit. N is exact and Cl is Measured. No seam.
   function Central_Interval (N : Natural; Cl : Measured) return Pair_Result;

   --  Items (1) is p and Items (2) is z. The join at q = mu_over_sigma**2 is
   --  smooth, so there is no seam; at q = 0 the slope is not finite.
   function P_Value_Q_Tilde
     (Q, Mu_Over_Sigma : Measured; R : Correlation := Identity)
      return Pair_Result;

   --  Discovery significance with an uncertain background; S, B and Sigma_B
   --  are Measured. The two branches meet at s = b / 2 with the same value
   --  and slope, so there is no seam.
   function Asimov_Discovery_Z_Unc
     (S, B, Sigma_B : Measured; R : Correlation_3 := Identity_3)
      return Measured_Result_3;

   --  Gross-Vitells global p-value and trials factor. No seam; at q = 0 the
   --  slope is not finite, so a nonzero std_dev for q is unavailable.
   function Gross_Vitells_P_Global
     (Q, N_Ref, Q_Ref : Measured; R : Correlation_3 := Identity_3)
      return Measured_Result_3;
   function Trials_Factor
     (Q, N_Ref, Q_Ref : Measured; R : Correlation_3 := Identity_3)
      return Measured_Result_3;

   --  The reflection at p = 1/2 is smooth, so there is no seam.
   function Expected_Cls_Limit
     (Sigma, Cl, N_Sigma : Measured; R : Correlation_3 := Identity_3)
      return Measured_Result_3;

   --  Functions with four real inputs and two outputs (Fc_Interval).
   type Gradient_Array_4 is array (1 .. 4) of Real;
   type Correlation_4 is array (1 .. 4, 1 .. 4) of Real;
   Identity_4 : constant Correlation_4 :=
     [[1.0, 0.0, 0.0, 0.0],
      [0.0, 1.0, 0.0, 0.0],
      [0.0, 0.0, 1.0, 0.0],
      [0.0, 0.0, 0.0, 1.0]];

   type Output_4 (Available : Boolean := False) is record
      case Available is
         when True =>
            Value    : Real;
            Std_Dev  : Real;
            Note     : Uncertain.Note;
            Gradient : Gradient_Array_4;

         when False =>
            null;
      end case;
   end record;

   type Output_Pair_4 is array (1 .. 2) of Output_4;

   type Pair_Result_4 (Success : Boolean := False) is record
      case Success is
         when True =>
            Items : Output_Pair_4;

         when False =>
            Fault : Error;
      end case;
   end record;

   --  Feldman-Cousins interval of the signal mean; N is exact, B, Cl, Step
   --  and Mu_Max are Measured. Items (1) is the lower and Items (2) the upper
   --  end. The ends are grid points, so each gradient is 0. SEAM: an input
   --  with a standard deviation above 0 is probed at value +/- 2 std_dev; an
   --  end that moves there is unavailable, the other end stays.
   function Fc_Interval
     (N                   : Natural;
      B, Cl, Step, Mu_Max : Measured;
      R                   : Correlation_4 := Identity_4) return Pair_Result_4;

   function Lr_Discovery_Z (N : Natural; B : Measured) return Measured_Result;
   function Sidak_P_Global
     (P_Local, Trials : Measured; R : Correlation := Identity)
      return Measured_Result;
   --  CLs upper signal limit. N stays exact. The measured overload also
   --  returns the gradient [d/db, d/dcl] and accepts a correlation matrix.
   --  Errors and nominal values are those of Counting.Cls_Upper_Limit;
   --  invalid deviations or correlation fail before the plain call.
   function Cls_Upper_Limit
     (N : Natural; B, Cl : Measured; R : Correlation := Identity)
      return Measured_Result;

   type Output_Bands is array (1 .. 5) of Output;
   type Bands_Result (Success : Boolean := False) is record
      case Success is
         when True =>
            Items : Output_Bands;

         when False =>
            Fault : Error;
      end case;
   end record;
   --  Expected CLs limits, in minus-two to plus-two sigma order. Each item
   --  holds its own gradient and availability. A background quantile seam
   --  within two standard deviations makes a jump unavailable; a corner
   --  with step <= 1/100 of the uncertainty uses the larger side, inflated
   --  by the step, with Near_Limit for b. Other bands remain available.
   function Cls_Expected_Limits
     (B, Cl : Measured; R : Correlation := Identity) return Bands_Result;
end Ricemath_Phys_Stats.Uncertain;
