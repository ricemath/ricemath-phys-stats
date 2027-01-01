with Ada.Strings.Unbounded;
with Ada.Numerics.Long_Elementary_Functions;
with Ada.Text_IO;
with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Phys_Stats;
with Ricemath_Phys_Stats.Asimov;
with Ricemath_Phys_Stats.Asymptotic;
with Ricemath_Phys_Stats.Counting;
with Ricemath_Phys_Stats.Fc_Poisson;
with Ricemath_Phys_Stats.Lee;
with Ricemath_Phys_Stats.Poisson;
with Ricemath_Phys_Stats.Limits;
with Ricemath_Phys_Stats.Onoff;
with Ricemath_Phys_Stats.Uncertain;
--  SPARK_Mode is Off: tests compare IEEE float values and representations.

package body Uncertain_Tests
  with SPARK_Mode => Off
is
   use AUnit.Assertions;
   use Ada.Strings.Unbounded;

   package U is new Ricemath_Phys_Stats.Uncertain (Long_Float);
   package A is new Ricemath_Phys_Stats.Asymptotic (Long_Float);
   package O is new Ricemath_Phys_Stats.Onoff (Long_Float);
   package L is new Ricemath_Phys_Stats.Limits (Long_Float);
   package C is new Ricemath_Phys_Stats.Counting (Long_Float);
   package Asi is new Ricemath_Phys_Stats.Asimov (Long_Float);
   package Lee is new Ricemath_Phys_Stats.Lee (Long_Float);
   package Po is new Ricemath_Phys_Stats.Poisson (Long_Float);
   package Fc is new Ricemath_Phys_Stats.Fc_Poisson (Long_Float);
   use type U.Note_Kind;

   Tol : constant Long_Float := 1.0E-9;

   function Near (Got, Want : Long_Float) return Boolean
   is (abs (Got - Want) <= Tol * (abs Want + 1.0E-300));

   function Same_Bits (X, Y : Long_Float) return Boolean
   is (X = Y and then (X /= 0.0 or else (1.0 / X > 0.0) = (1.0 / Y > 0.0)));

   type Fields is array (1 .. 6) of Unbounded_String;

   --  Split one tab-separated line; the unused fields stay empty.
   function Split (Line : String; Sep : Character) return Fields is
      Result : Fields;
      Index  : Positive := 1;
   begin
      for C of Line loop
         if C = Sep and then Index < Fields'Last then
            Index := Index + 1;
         else
            Append (Result (Index), C);
         end if;
      end loop;
      return Result;
   end Split;

   function F (S : Unbounded_String) return Long_Float
   is (Fixture_Reader.Parse_Float (To_String (S)));

   --  The reference file lives in tests/data of the repository.
   Reference : constant String := "tests/data/uncertain_reference.tsv";

   procedure Each_Row
     (Name : String; Visit : not null access procedure (R : Fields))
   is
      File  : Ada.Text_IO.File_Type;
      Found : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Reference);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            Row  : constant Fields := Split (Line, ASCII.HT);
         begin
            if Line'Length > 0
              and then Line (Line'First) /= '#'
              and then To_String (Row (1)) = Name
            then
               Found := Found + 1;
               Visit (Row);
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Found > 0, "reference rows for " & Name);
   end Each_Row;

   procedure Test_Cls_From_Q (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      procedure Visit (R : Fields) is
         In_Q  : constant Fields := Split (To_String (R (3)), ';');
         Grad  : constant Fields := Split (To_String (R (5)), ';');
         Q     : constant Long_Float := F (In_Q (1));
         Qa    : constant Long_Float := F (In_Q (2));
         Plain : constant A.Result := A.Cls_From_Q (Q, Qa);
         V     : constant U.Measured_Result :=
           U.Cls_From_Q ((Q, 0.01), (Qa, 0.02));
      begin
         if To_String (R (2)) = "0" then
            Assert (V.Success, "cls_from_q available");
            Assert (Near (V.Value, F (R (4))), "reference value");
            Assert (Near (V.Gradient (1), F (Grad (1))), "reference d/dq");
            Assert (Near (V.Gradient (2), F (Grad (2))), "reference d/dqa");
            Assert
              (Same_Bits (V.Value, Plain.Value), "bits of the plain value");
         end if;
      end Visit;
   begin
      Each_Row ("cls_from_q", Visit'Access);
   end Test_Cls_From_Q;

   procedure Test_Li_Ma_Z (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      procedure Visit (R : Fields) is
         Counts : constant Fields := Split (To_String (R (2)), ':');
         N_On   : constant Natural := Natural (F (Counts (1)));
         N_Off  : constant Natural := Natural (F (Counts (2)));
         Alpha  : constant Long_Float := F (R (3));
         Plain  : constant O.Result := O.Li_Ma_Z (N_On, N_Off, Alpha);
         V      : constant U.Measured_Result :=
           U.Li_Ma_Z (N_On, N_Off, (Alpha, 0.01));
      begin
         Assert (V.Success, "li_ma_z available");
         Assert (Near (V.Value, F (R (4))), "reference value");
         Assert (Near (V.Gradient (1), F (R (5))), "reference slope");
         Assert (Same_Bits (V.Value, Plain.Value), "bits of the plain value");
      end Visit;
   begin
      Each_Row ("li_ma_z", Visit'Access);
   end Test_Li_Ma_Z;

   procedure Test_Lower_Limit (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Step  : constant Long_Float := 1.0E-6;
      Plain : constant L.Result := L.Lower_Limit (4, 0.9);
      V     : constant U.Measured_Result := U.Lower_Limit (4, (0.9, 0.01));
      Hi    : constant L.Result := L.Lower_Limit (4, 0.9 + Step);
      Lo    : constant L.Result := L.Lower_Limit (4, 0.9 - Step);
      Edge  : constant U.Measured_Result := U.Lower_Limit (4, (0.99, 0.01));
      Zero  : constant U.Measured_Result := U.Lower_Limit (0, (0.9, 0.01));
   begin
      Assert (V.Success and then Plain.Success, "lower_limit available");
      Assert (Same_Bits (V.Value, Plain.Value), "bits of the plain value");
      Assert
        (abs (V.Gradient (1) - (Hi.Value - Lo.Value) / (2.0 * Step))
         <= 1.0E-5 * abs V.Gradient (1),
         "slope equals the finite difference");
      Assert (Near (V.Std_Dev, abs V.Gradient (1) * 0.01), "std_dev");
      Assert
        (Edge.Success and then Edge.Note.Kind = U.Near_Limit,
         "near_limit near mu_max = 0");
      Assert
        (Zero.Success and then Zero.Value = 0.0 and then Zero.Std_Dev = 0.0,
         "n = 0 is constant zero");
   end Test_Lower_Limit;

   procedure Test_Lr_Discovery_Z (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      procedure Visit (R : Fields) is
         N     : constant Natural := Natural (F (R (2)));
         B     : constant Long_Float := F (R (3));
         Plain : constant C.Result := C.Lr_Discovery_Z (N, B);
         V     : constant U.Measured_Result := U.Lr_Discovery_Z (N, (B, 0.01));
      begin
         Assert (V.Success, "lr_discovery_z available");
         Assert (Near (V.Value, F (R (4))), "reference value");
         Assert (Near (V.Gradient (1), F (R (5))), "reference slope");
         Assert (Same_Bits (V.Value, Plain.Value), "bits of the plain value");
      end Visit;
      Edge : constant U.Measured_Result := U.Lr_Discovery_Z (3, (0.01, 0.01));
      Err  : constant C.Result := C.Lr_Discovery_Z (3, 0.0);
      Bad  : constant U.Measured_Result := U.Lr_Discovery_Z (3, (0.0, 0.01));
   begin
      Each_Row ("lr_discovery_z", Visit'Access);
      Assert
        (Edge.Success and then Edge.Note.Kind = U.Near_Limit,
         "near_limit near b = 0");
      Assert (not Err.Success, "plain error stays");
      Assert (not Bad.Success, "uncertain form reports the plain error");
   end Test_Lr_Discovery_Z;

   procedure Test_Sidak (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      procedure Visit (R : Fields) is
         In_V  : constant Fields := Split (To_String (R (3)), ';');
         Grad  : constant Fields := Split (To_String (R (5)), ';');
         P     : constant Long_Float := F (In_V (1));
         N     : constant Long_Float := F (In_V (2));
         Plain : constant Lee.Result := Lee.Sidak_P_Global (P, N);
         V     : constant U.Measured_Result :=
           U.Sidak_P_Global ((P, 0.001), (N, 0.1));
      begin
         Assert (V.Success, "sidak available");
         Assert (Near (V.Value, F (R (4))), "reference value");
         Assert (Near (V.Gradient (1), F (Grad (1))), "reference d/dp");
         Assert (Near (V.Gradient (2), F (Grad (2))), "reference d/dn");
         Assert (Same_Bits (V.Value, Plain.Value), "bits of the plain value");
      end Visit;
      Corr : constant U.Correlation := [[1.0, 0.5], [0.5, 1.0]];
      Ind  : constant U.Measured_Result :=
        U.Sidak_P_Global ((0.1, 0.01), (3.5, 0.2));
      Cor  : constant U.Measured_Result :=
        U.Sidak_P_Global ((0.1, 0.01), (3.5, 0.2), Corr);
      G    : constant U.Gradient_Array := Cor.Gradient;
      Want : constant Long_Float :=
        Ada.Numerics.Long_Elementary_Functions.Sqrt
          ((G (1) * 0.01)
           **2
           + (G (2) * 0.2)**2
           + 2.0 * 0.5 * G (1) * 0.01 * G (2) * 0.2);
      Edge : constant U.Measured_Result :=
        U.Sidak_P_Global ((0.999, 0.01), (3.5, 0.2));
      Err  : constant Lee.Result := Lee.Sidak_P_Global (0.1, 0.5);
      Bad  : constant U.Measured_Result :=
        U.Sidak_P_Global ((0.1, 0.01), (0.5, 0.0));
   begin
      Each_Row ("sidak_p_global", Visit'Access);
      Assert (Near (Cor.Std_Dev, Want), "variance has the correlation term");
      Assert (Ind.Std_Dev /= Cor.Std_Dev, "correlation changes the result");
      Assert
        (Edge.Success and then Edge.Note.Kind = U.Near_Limit,
         "near_limit near p = 1");
      Assert (not Err.Success and then not Bad.Success, "plain error stays");
   end Test_Sidak;

   procedure Test_Poisson_And_Upper
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Step : constant Long_Float := 1.0E-6;

      procedure Check
        (Name  : String;
         Plain : Po.Result;
         V     : U.Measured_Result;
         Hi    : Po.Result;
         Lo    : Po.Result) is
      begin
         Assert (V.Success and then Plain.Success, Name & " available");
         Assert
           (Same_Bits (V.Value, Plain.Value), Name & " bits of plain value");
         Assert
           (abs (V.Gradient (1) - (Hi.Value - Lo.Value) / (2.0 * Step))
            <= 1.0E-5 * abs V.Gradient (1),
            Name & " slope equals the finite difference");
         Assert
           (Near (V.Std_Dev, abs V.Gradient (1) * 0.1), Name & " std_dev");
      end Check;

      Cl_Step : constant Long_Float := 1.0E-6;
      Up      : constant L.Result := L.Upper_Limit (4, 0.9);
      UV      : constant U.Measured_Result := U.Upper_Limit (4, (0.9, 0.01));
      UHi     : constant L.Result := L.Upper_Limit (4, 0.9 + Cl_Step);
      ULo     : constant L.Result := L.Upper_Limit (4, 0.9 - Cl_Step);
      Edge    : constant U.Measured_Result := U.Poisson_Pmf (3, (0.05, 0.1));
      Zero    : constant U.Measured_Result := U.Poisson_Sf (0, (2.0, 0.1));
      Err     : constant Po.Result := Po.Poisson_Pmf (3, -1.0);
      Bad     : constant U.Measured_Result := U.Poisson_Pmf (3, (-1.0, 0.1));
   begin
      Check
        ("pmf",
         Po.Poisson_Pmf (3, 2.5),
         U.Poisson_Pmf (3, (2.5, 0.1)),
         Po.Poisson_Pmf (3, 2.5 + Step),
         Po.Poisson_Pmf (3, 2.5 - Step));
      Check
        ("cdf",
         Po.Poisson_Cdf (3, 2.5),
         U.Poisson_Cdf (3, (2.5, 0.1)),
         Po.Poisson_Cdf (3, 2.5 + Step),
         Po.Poisson_Cdf (3, 2.5 - Step));
      Check
        ("sf",
         Po.Poisson_Sf (3, 2.5),
         U.Poisson_Sf (3, (2.5, 0.1)),
         Po.Poisson_Sf (3, 2.5 + Step),
         Po.Poisson_Sf (3, 2.5 - Step));
      Assert (UV.Success and then Up.Success, "upper_limit available");
      Assert (Same_Bits (UV.Value, Up.Value), "upper_limit bits");
      Assert
        (abs (UV.Gradient (1) - (UHi.Value - ULo.Value) / (2.0 * Cl_Step))
         <= 1.0E-5 * abs UV.Gradient (1),
         "upper_limit slope equals the finite difference");
      Assert
        (Edge.Success and then Edge.Note.Kind = U.Near_Limit,
         "near_limit near mu = 0");
      Assert (Zero.Success and then Zero.Gradient (1) = 0.0, "n = 0 sf slope");
      Assert (not Err.Success and then not Bad.Success, "plain error stays");
   end Test_Poisson_And_Upper;

   procedure Test_Onoff (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      procedure Visit (Name : String; R : Fields) is
         Counts : constant Fields := Split (To_String (R (2)), ':');
         In_V   : constant Fields := Split (To_String (R (3)), ';');
         Grad   : constant Fields := Split (To_String (R (5)), ';');
         N_On   : constant Natural := Natural (F (Counts (1)));
         N_Off  : constant Natural := Natural (F (Counts (2)));
         Tau    : constant Long_Float := F (In_V (1));
         S      : constant Long_Float := F (In_V (2));
         Q      : constant Boolean := Name = "onoff_q";
         Plain  : constant O.Result :=
           (if Q
            then O.Onoff_Q (N_On, N_Off, Tau, S)
            else O.Onoff_Profile_B (N_On, N_Off, Tau, S));
         V      : constant U.Measured_Result :=
           (if Q
            then U.Onoff_Q (N_On, N_Off, (Tau, 0.0), (S, 0.0))
            else U.Onoff_Profile_B (N_On, N_Off, (Tau, 0.0), (S, 0.0)));
      begin
         Assert (V.Success, Name & " available");
         Assert (Near (V.Value, F (R (4))), Name & " reference value");
         Assert (Near (V.Gradient (1), F (Grad (1))), Name & " d/dtau");
         Assert (Near (V.Gradient (2), F (Grad (2))), Name & " d/ds");
         Assert
           (Same_Bits (V.Value, Plain.Value), Name & " bits of plain value");
      end Visit;
      procedure Visit_B (R : Fields) is
      begin
         Visit ("onoff_profile_b", R);
      end Visit_B;
      procedure Visit_Q (R : Fields) is
      begin
         Visit ("onoff_q", R);
      end Visit_Q;
      Corr   : constant U.Correlation := [[1.0, 0.5], [0.5, 1.0]];
      Ind    : constant U.Measured_Result :=
        U.Onoff_Q (10, 20, (2.0, 0.1), (3.0, 0.5));
      Cor    : constant U.Measured_Result :=
        U.Onoff_Q (10, 20, (2.0, 0.1), (3.0, 0.5), Corr);
      G      : constant U.Gradient_Array := Cor.Gradient;
      Want   : constant Long_Float :=
        Ada.Numerics.Long_Elementary_Functions.Sqrt
          ((G (1) * 0.1)
           **2
           + (G (2) * 0.5)**2
           + 2.0 * 0.5 * G (1) * 0.1 * G (2) * 0.5);
      Seam   : constant U.Measured_Result :=
        U.Onoff_Profile_B (4, 0, (1.0, 0.0), (1.9, 0.5));
      Near_T : constant U.Measured_Result :=
        U.Onoff_Profile_B (10, 20, (0.1, 0.1), (3.0, 0.5));
      Err    : constant O.Result := O.Onoff_Q (10, 20, 0.0, 3.0);
      Bad    : constant U.Measured_Result :=
        U.Onoff_Q (10, 20, (0.0, 0.1), (3.0, 0.5));
   begin
      Each_Row ("onoff_profile_b", Visit_B'Access);
      Each_Row ("onoff_q", Visit_Q'Access);
      Assert (Near (Cor.Std_Dev, Want), "variance has the correlation term");
      Assert (Ind.Std_Dev /= Cor.Std_Dev, "correlation changes the result");
      Assert
        (Seam.Success and then Seam.Note.Kind = U.Near_Limit,
         "seam n_off = 0 has near_limit");
      Assert
        (Near_T.Success and then Near_T.Note.Kind = U.Near_Limit,
         "near_limit near tau = 0");
      Assert (not Err.Success and then not Bad.Success, "plain error stays");
   end Test_Onoff;

   procedure Test_Cases (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Corr      : constant U.Correlation := [[1.0, 0.5], [0.5, 1.0]];
      Plain     : constant U.Measured_Result :=
        U.Cls_From_Q ((2.0, 0.1), (6.0, 0.2));
      Corr_R    : constant U.Measured_Result :=
        U.Cls_From_Q ((2.0, 0.1), (6.0, 0.2), Corr);
      G         : constant U.Gradient_Array := Corr_R.Gradient;
      Want      : constant Long_Float :=
        Ada.Numerics.Long_Elementary_Functions.Sqrt
          ((G (1) * 0.1)
           **2
           + (G (2) * 0.2)**2
           + 2.0 * 0.5 * G (1) * 0.1 * G (2) * 0.2);
      Seam      : constant U.Measured_Result :=
        U.Cls_From_Q ((0.0, 0.1), (6.0, 0.2));
      Exact     : constant U.Measured_Result :=
        U.Cls_From_Q ((0.0, 0.0), (6.0, 0.0));
      Near_Zero : constant U.Measured_Result :=
        U.Cls_From_Q ((0.1, 0.1), (6.0, 0.2));
      Bad       : constant U.Measured_Result :=
        U.Cls_From_Q ((2.0, 0.1), (6.0, 0.2), [[1.0, 2.0], [2.0, 1.0]]);
   begin
      Assert (Plain.Success and then Corr_R.Success, "cases available");
      Assert
        (Near (Corr_R.Std_Dev, Want), "variance has the correlation term");
      Assert (Corr_R.Std_Dev > Plain.Std_Dev, "positive correlation adds");
      Assert (not Seam.Success, "slope at q = 0 is unavailable");
      Assert (not Exact.Success, "the gradient is promised, so also exact");
      Assert
        (Near_Zero.Success and then Near_Zero.Note.Kind = U.Near_Limit,
         "near_limit near q = 0");
      Assert (not Bad.Success, "invalid correlation is refused");
   end Test_Cases;

   procedure Test_P_Value_From_Q (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      procedure Visit (R : Fields) is
         Q     : constant Long_Float := F (R (3));
         Plain : constant A.Pair_Result := A.P_Value_From_Q (Q);
         V     : constant U.Pair_Result := U.P_Value_From_Q ((Q, 0.01));
         K     : constant Positive := Positive'Value (To_String (R (2))) + 1;
      begin
         Assert (V.Success and then Plain.Success, "available");
         Assert (V.Items (K).Available, "output available");
         Assert (Near (V.Items (K).Value, F (R (4))), "reference value");
         Assert
           (Near (V.Items (K).Gradient (1), F (R (5))), "reference slope");
         Assert
           (Same_Bits
              (V.Items (K).Value, (if K = 1 then Plain.P else Plain.Z)),
            "bits of the plain value");
      end Visit;
      Seam      : constant U.Pair_Result := U.P_Value_From_Q ((0.0, 0.01));
      Flat      : constant U.Pair_Result := U.P_Value_From_Q ((0.0, 0.0));
      Near_Zero : constant U.Pair_Result := U.P_Value_From_Q ((0.01, 0.01));
   begin
      Each_Row ("p_value_from_q", Visit'Access);
      Assert (not Seam.Success, "slope at q = 0 is unavailable");
      Assert (Flat.Success, "exact q = 0 is available");
      Assert
        (Near_Zero.Success
         and then Near_Zero.Items (1).Note.Kind = U.Near_Limit,
         "near_limit near q = 0");
   end Test_P_Value_From_Q;

   procedure Test_Discovery_P_Value
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      procedure Visit (R : Fields) is
         Pair  : constant Fields := Split (To_String (R (2)), ':');
         N     : constant Natural := Natural (F (Pair (1)));
         K     : constant Positive := Natural (F (Pair (2))) + 1;
         B     : constant Long_Float := F (R (3));
         Plain : constant C.Pair_Result := C.Discovery_P_Value (N, B);
         V     : constant U.Pair_Result := U.Discovery_P_Value (N, (B, 0.01));
      begin
         Assert (V.Success and then Plain.Success, "available");
         Assert (Near (V.Items (K).Value, F (R (4))), "reference value");
         Assert
           (Near (V.Items (K).Gradient (1), F (R (5))), "reference slope");
         Assert
           (Same_Bits (V.Items (K).Value, Plain.Value (K)),
            "bits of the plain value");
      end Visit;
      Edge : constant U.Pair_Result := U.Discovery_P_Value (3, (0.01, 0.01));
   begin
      Each_Row ("discovery_p_value", Visit'Access);
      Assert
        (Edge.Success and then Edge.Items (1).Note.Kind = U.Near_Limit,
         "near_limit near b = 0");
   end Test_Discovery_P_Value;

   procedure Test_P_Value_Q_Tilde (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      procedure Visit (R : Fields) is
         In_Q  : constant Fields := Split (To_String (R (3)), ';');
         Grad  : constant Fields := Split (To_String (R (5)), ';');
         Q     : constant Long_Float := F (In_Q (1));
         M     : constant Long_Float := F (In_Q (2));
         K     : constant Positive := Positive'Value (To_String (R (2))) + 1;
         Plain : constant A.Pair_Result := A.P_Value_Q_Tilde (Q, M);
         V     : constant U.Pair_Result :=
           U.P_Value_Q_Tilde ((Q, 0.01), (M, 0.02));
      begin
         Assert (V.Success and then Plain.Success, "available");
         Assert (Near (V.Items (K).Value, F (R (4))), "reference value");
         Assert (Near (V.Items (K).Gradient (1), F (Grad (1))), "d/dq");
         Assert (Near (V.Items (K).Gradient (2), F (Grad (2))), "d/dm");
         Assert
           (Same_Bits
              (V.Items (K).Value, (if K = 1 then Plain.P else Plain.Z)),
            "bits of the plain value");
      end Visit;
      Corr : constant U.Correlation := [[1.0, 0.5], [0.5, 1.0]];
      Ind  : constant U.Pair_Result :=
        U.P_Value_Q_Tilde ((9.0, 0.3), (2.0, 0.2));
      Cor  : constant U.Pair_Result :=
        U.P_Value_Q_Tilde ((9.0, 0.3), (2.0, 0.2), Corr);
      Zero : constant U.Pair_Result :=
        U.P_Value_Q_Tilde ((0.0, 0.01), (2.0, 0.0));
      Edge : constant U.Pair_Result :=
        U.P_Value_Q_Tilde ((0.01, 0.01), (2.0, 0.0));
   begin
      Each_Row ("p_value_q_tilde", Visit'Access);
      Assert
        (Ind.Success
         and then Cor.Success
         and then Ind.Items (2).Std_Dev /= Cor.Items (2).Std_Dev,
         "correlation changes the standard deviation");
      Assert (not Zero.Success, "slope at q = 0 is unavailable");
      Assert
        (Edge.Success and then Edge.Items (1).Note.Kind = U.Near_Limit,
         "near_limit near q = 0");
   end Test_P_Value_Q_Tilde;

   --  Reference rows of the three-input functions: inputs "a;b;c" and the
   --  gradient "ga;gb;gc"; the std_dev of every input is 0.01.
   procedure Three_Rows
     (Name  : String;
      Plain :
        not null access function (A, B, C : Long_Float) return Long_Float;
      Form  :
        not null access function
          (A, B, C : U.Measured; R : U.Correlation_3)
           return U.Measured_Result_3)
   is
      procedure Visit (R : Fields) is
         In_Q : constant Fields := Split (To_String (R (3)), ';');
         Grad : constant Fields := Split (To_String (R (5)), ';');
         A    : constant Long_Float := F (In_Q (1));
         B    : constant Long_Float := F (In_Q (2));
         C    : constant Long_Float := F (In_Q (3));
         V    : constant U.Measured_Result_3 :=
           Form ((A, 0.01), (B, 0.01), (C, 0.01), U.Identity_3);
      begin
         Assert (V.Success, Name & " available");
         Assert (Near (V.Value, F (R (4))), Name & " reference value");
         Assert
           (Same_Bits (V.Value, Plain (A, B, C)), Name & " bits of plain");
         for I in 1 .. 3 loop
            Assert
              (Near (V.Gradient (I), F (Grad (I))), Name & " reference slope");
         end loop;
      end Visit;
   begin
      Each_Row (Name, Visit'Access);
   end Three_Rows;

   function Plain_Gv (A, B, C : Long_Float) return Long_Float
   is (Lee.Gross_Vitells_P_Global (A, B, C).Value);
   function Plain_Tf (A, B, C : Long_Float) return Long_Float
   is (Lee.Trials_Factor (A, B, C).Value);
   function Plain_Ecl (X, Y, Z : Long_Float) return Long_Float
   is (A.Expected_Cls_Limit (X, Y, Z).Value);

   function Plain_Unc (X, Y, Z : Long_Float) return Long_Float
   is (Asi.Asimov_Discovery_Z_Unc (X, Y, Z).Value);

   procedure Test_Three_Input (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Overflow_Zero : constant Long_Float :=
        U.Std_Dev_Of ([1.0E200, 1.0], [0.0, 1.0]);
      Overflow_Corr : constant Long_Float :=
        U.Std_Dev_Of
          ([1.0E200, 1.0E200], [1.0, 1.0], [[1.0, -0.5], [-0.5, 1.0]]);
      Ordinary      : constant Long_Float :=
        U.Std_Dev_Of ([3.0, 4.0], [2.0, 1.0]);
      Corr          : constant U.Correlation_3 :=
        [[1.0, 0.5, 0.0], [0.5, 1.0, 0.0], [0.0, 0.0, 1.0]];
      Ind           : constant U.Measured_Result_3 :=
        U.Trials_Factor ((9.0, 0.3), (3.0, 0.2), (1.0, 0.1));
      Cor           : constant U.Measured_Result_3 :=
        U.Trials_Factor ((9.0, 0.3), (3.0, 0.2), (1.0, 0.1), Corr);
      Zero          : constant U.Measured_Result_3 :=
        U.Gross_Vitells_P_Global ((0.0, 0.1), (3.0, 0.0), (1.0, 0.0));
      Flat          : constant U.Measured_Result_3 :=
        U.Gross_Vitells_P_Global ((0.0, 0.0), (3.0, 0.0), (1.0, 0.0));
      Edge          : constant U.Measured_Result_3 :=
        U.Gross_Vitells_P_Global ((0.01, 0.01), (3.0, 0.0), (1.0, 0.0));
      Bad           : constant U.Measured_Result_3 :=
        U.Trials_Factor
          ((9.0, 0.3),
           (3.0, 0.2),
           (1.0, 0.1),
           [[1.0, 2.0, 0.0], [2.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
      Lim           : constant U.Measured_Result_3 :=
        U.Expected_Cls_Limit ((1.0, 0.1), (0.5, 0.3), (0.0, 0.0));
   begin
      Assert (Overflow_Zero = 1.0, "zero deviation avoids overflow");
      Assert (Overflow_Corr = 1.0E200, "scaled negative correlation");
      Assert
        (Ordinary = Ada.Numerics.Long_Elementary_Functions.Sqrt (52.0),
         "ordinary variance");
      Three_Rows
        ("gross_vitells_p_global",
         Plain_Gv'Access,
         U.Gross_Vitells_P_Global'Access);
      Three_Rows
        ("asimov_discovery_z_unc",
         Plain_Unc'Access,
         U.Asimov_Discovery_Z_Unc'Access);
      Three_Rows ("trials_factor", Plain_Tf'Access, U.Trials_Factor'Access);
      Three_Rows
        ("expected_cls_limit", Plain_Ecl'Access, U.Expected_Cls_Limit'Access);
      Assert (Ind.Success and then Cor.Success, "available");
      Assert (Ind.Std_Dev /= Cor.Std_Dev, "correlation changes std_dev");
      Assert (not Zero.Success, "slope at q = 0 is unavailable");
      Assert (Flat.Success, "exact q = 0 is available");
      Assert
        (Edge.Success and then Edge.Note.Kind = U.Near_Limit,
         "near_limit near q = 0");
      Assert (not Bad.Success, "invalid correlation is refused");
      Assert
        (Lim.Success and then Lim.Note.Kind = U.Near_Limit,
         "near_limit for cl near 0");
   end Test_Three_Input;

   procedure Test_Fc_Interval (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Plain : constant Fc.Interval_Result :=
        Fc.Fc_Interval (3, 1.0, 0.9, 0.05, 12.0);
      Exact : constant U.Pair_Result_4 :=
        U.Fc_Interval (3, (1.0, 0.0), (0.9, 0.0), (0.05, 0.0), (12.0, 0.0));
      Wide  : constant U.Pair_Result_4 :=
        U.Fc_Interval (3, (1.0, 0.0), (0.9, 0.04), (0.05, 0.0), (12.0, 0.0));
      Corr  : constant U.Correlation_4 :=
        [[1.0, 0.5, 0.0, 0.0],
         [0.5, 1.0, 0.0, 0.0],
         [0.0, 0.0, 1.0, 0.0],
         [0.0, 0.0, 0.0, 1.0]];
      Cor   : constant U.Pair_Result_4 :=
        U.Fc_Interval
          (3, (1.0, 0.001), (0.9, 0.0001), (0.05, 0.0), (12.0, 0.0), Corr);
      Edge  : constant U.Pair_Result_4 :=
        U.Fc_Interval (3, (1.0, 0.0), (0.9, 0.0), (0.05, 0.0), (12.0, 7.0));
      Bad   : constant U.Pair_Result_4 :=
        U.Fc_Interval (3, (1.0, -1.0), (0.9, 0.0), (0.05, 0.0), (12.0, 0.0));
      Err   : constant U.Pair_Result_4 :=
        U.Fc_Interval (3, (1.0, 0.0), (1.5, 0.0), (0.05, 0.0), (12.0, 0.0));
   begin
      Assert (Plain.Success and then Exact.Success, "plain and exact succeed");
      for K in 1 .. 2 loop
         Assert
           (Exact.Items (K).Available
            and then Same_Bits (Exact.Items (K).Value, Plain.Value (K)),
            "bits of the plain value");
         Assert (Exact.Items (K).Std_Dev = 0.0, "exact input has no spread");
         Assert
           ((for all G of Exact.Items (K).Gradient => G = 0.0),
            "ends are piecewise constant");
      end loop;
      Assert
        (not Wide.Success
         or else not (Wide.Items (1).Available and Wide.Items (2).Available),
         "an end that jumps within 2 std_dev is unavailable");
      Assert (Cor.Success, "correlated call is accepted");
      Assert
        (Edge.Success
         and then (for all K in 1 .. 2 =>
                     not Edge.Items (K).Available
                     or else Edge.Items (K).Note.Kind = U.Near_Limit),
         "near_limit near mu_max = 0");
      Assert (not Bad.Success, "negative std_dev is refused");
      Assert (not Err.Success, "plain error stays");
   end Test_Fc_Interval;

   procedure Test_Central_Interval
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      H     : constant Long_Float := 1.0E-6;
      Cl    : constant Long_Float := 0.9;
      V     : constant U.Pair_Result := U.Central_Interval (4, (Cl, 0.01));
      Plain : constant L.Pair_Result := L.Central_Interval (4, Cl);
      Up    : constant L.Pair_Result := L.Central_Interval (4, Cl + H);
      Down  : constant L.Pair_Result := L.Central_Interval (4, Cl - H);
      Zero  : constant U.Pair_Result := U.Central_Interval (0, (Cl, 0.01));
      Edge  : constant U.Pair_Result := U.Central_Interval (4, (0.99, 0.01));
   begin
      Assert (V.Success and then Plain.Success, "available");
      for K in 1 .. 2 loop
         Assert
           (Same_Bits (V.Items (K).Value, Plain.Value (K)),
            "bits of the plain value");
         Assert
           (abs (V.Items (K).Gradient (1)
                 - (Up.Value (K) - Down.Value (K)) / (2.0 * H))
            < 1.0E-5,
            "slope agrees with the central difference");
         Assert
           (abs (V.Items (K).Std_Dev - 0.01 * abs V.Items (K).Gradient (1))
            < 1.0E-12,
            "standard deviation");
      end loop;
      Assert
        (Zero.Success and then Zero.Items (1).Gradient (1) = 0.0,
         "lower limit of n = 0 is flat");
      Assert
        (Edge.Success and then Edge.Items (1).Note.Kind = U.Near_Limit,
         "near_limit near mu_max = 0");
   end Test_Central_Interval;

   procedure Test_Cls_Limits (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      procedure Visit (R : Fields) is
         Inputs : constant Fields := Split (To_String (R (3)), ';');
         Grad   : constant Fields := Split (To_String (R (5)), ';');
         N      : constant Natural := Natural (F (R (2)));
         B      : constant Long_Float := F (Inputs (1));
         Cl     : constant Long_Float := F (Inputs (2));
         Plain  : constant C.Result := C.Cls_Upper_Limit (N, B, Cl);
         V      : constant U.Measured_Result :=
           U.Cls_Upper_Limit (N, (B, 0.001), (Cl, 0.001));
         Corr   : constant U.Correlation := [[1.0, 0.5], [0.5, 1.0]];
         W      : constant U.Measured_Result :=
           U.Cls_Upper_Limit (N, (B, 0.001), (Cl, 0.001), Corr);
      begin
         Assert
           (Plain.Success and then V.Success and then W.Success,
            "CLs upper available");
         Assert (Same_Bits (V.Value, Plain.Value), "CLs upper plain bits");
         Assert (Near (V.Value, F (R (4))), "CLs upper reference value");
         for I in 1 .. 2 loop
            Assert
              (abs (V.Gradient (I) - F (Grad (I)))
               <= 256.0
                  * Long_Float'Model_Epsilon
                  * Long_Float'Max (1.0, abs F (Grad (I))),
               "CLs upper reference gradient");
         end loop;
         Assert
           (Near (V.Std_Dev, U.Std_Dev_Of (V.Gradient, [0.001, 0.001])),
            "CLs upper uncertainty");
         Assert
           (Near (W.Std_Dev, U.Std_Dev_Of (W.Gradient, [0.001, 0.001], Corr)),
            "CLs upper correlated uncertainty");
      end Visit;

      --  Replay every expected band and check the implicit slopes against
      --  differences of the plain limits away from quantile seams.
      Data : constant Fixture_Reader.Table :=
        Fixture_Reader.Read ("tests/fixtures/cases.tsv");
      Used : Natural := 0;
      Corr : constant U.Correlation := [[1.0, -0.5], [-0.5, 1.0]];
   begin
      Each_Row ("cls_upper_limit", Visit'Access);
      for Row of Data.Rows loop
         if To_String (Row (1)) = "cls_expected_limits"
           and then To_String (Row (5)) = "-"
         then
            declare
               Args : constant Fields := Split (To_String (Row (3)), ',');
               B    : constant Long_Float := F (Args (1));
               Cl   : constant Long_Float := F (Args (2));
               V    : constant U.Bands_Result :=
                 U.Cls_Expected_Limits ((B, 0.0), (Cl, 0.001));
               W    : constant U.Bands_Result :=
                 U.Cls_Expected_Limits ((B, 0.0), (Cl, 0.001), Corr);
               P    : constant C.Bands_Result := C.Cls_Expected_Limits (B, Cl);
               I    : constant Positive :=
                 Positive'Value (To_String (Row (4))) + 1;
            begin
               Assert
                 (V.Success and then P.Success and then W.Success,
                  "CLs bands available");
               Assert
                 (V.Items (I).Available and then W.Items (I).Available,
                  "CLs smooth band available");
               Assert
                 (Same_Bits (V.Items (I).Value, P.Value (I)),
                  "CLs band plain bits");
               Assert
                 (Near (V.Items (I).Value, F (Row (6))),
                  "CLs band replay value");
               Assert
                 (Near
                    (V.Items (I).Std_Dev,
                     abs V.Items (I).Gradient (2) * 0.001),
                  "CLs band uncertainty");
               declare
                  H  : constant Long_Float := 1.0E-6;
                  Hi : constant C.Bands_Result :=
                    C.Cls_Expected_Limits (B, Cl + H);
                  Lo : constant C.Bands_Result :=
                    C.Cls_Expected_Limits (B, Cl - H);
                  Bh : constant C.Bands_Result :=
                    C.Cls_Expected_Limits (B + H, Cl);
                  Bl : constant C.Bands_Result :=
                    C.Cls_Expected_Limits (B - H, Cl);
               begin
                  Assert
                    (Hi.Success
                     and then Lo.Success
                     and then Bh.Success
                     and then Bl.Success,
                     "CLs shifted inputs available");
                  Assert
                    (abs (V.Items (I).Gradient (2)
                          - (Hi.Value (I) - Lo.Value (I)) / (2.0 * H))
                     <= 1.0E-5 * abs V.Items (I).Gradient (2),
                     "CLs expected level slope");
                  Assert
                    (abs (V.Items (I).Gradient (1)
                          - (Bh.Value (I) - Bl.Value (I)) / (2.0 * H))
                     <= 1.0E-5,
                     "CLs expected background slope");
               end;
               Used := Used + 1;
            end;
         end if;
      end loop;
      Assert (Used >= 25, "all CLs bands replayed");
      Assert
        (not U.Cls_Upper_Limit (0, (-1.0, 0.0), (0.9, 0.0)).Success,
         "CLs plain error stays");
      Assert
        (not U.Cls_Upper_Limit (0, (1.0, -0.1), (0.9, 0.0)).Success,
         "CLs negative deviation rejected");
      Assert
        (not U.Cls_Expected_Limits ((0.0, 0.0), (0.9, 0.0)).Success,
         "CLs bands zero background rejected");
      declare
         Bad_R  : constant U.Correlation := [[1.0, 2.0], [2.0, 1.0]];
         Corner : constant U.Bands_Result :=
           U.Cls_Expected_Limits ((5.0, 1.0), (0.95, 100.0));
         Plain  : constant C.Bands_Result := C.Cls_Expected_Limits (5.0, 0.95);
      begin
         Assert
           (not U.Cls_Upper_Limit (3, (2.0, 0.1), (0.95, 0.01), Bad_R).Success,
            "CLs invalid correlation rejected");
         Assert
           (not U.Cls_Expected_Limits ((2.0, 0.1), (0.95, 0.01), Bad_R)
                  .Success,
            "CLs bands invalid correlation rejected");
         Assert (Corner.Success, "CLs corners available");
         for I in Corner.Items'Range loop
            Assert
              (Corner.Items (I).Available, "small quantile step is a corner");
            Assert
              (Same_Bits (Corner.Items (I).Value, Plain.Value (I)),
               "corner keeps nominal value");
            Assert
              (Corner.Items (I).Note.Kind = U.Near_Limit,
               "corner near-limit note");
         end loop;
      end;
      declare
         V       : constant U.Bands_Result :=
           U.Cls_Expected_Limits ((5.0, 1.0), (0.95, 0.01));
         Missing : Natural := 0;
         Edge    : constant U.Measured_Result :=
           U.Cls_Upper_Limit (0, (0.01, 0.01), (0.9, 0.01));
      begin
         Assert (V.Success, "CLs jump result");
         for Item of V.Items loop
            if not Item.Available then
               Missing := Missing + 1;
            end if;
         end loop;
         Assert (Missing > 0, "quantile jumps make bands unavailable");
         Assert
           (Edge.Success and then Edge.Note.Kind = U.Near_Limit,
            "CLs near background boundary");
      end;
   end Test_Cls_Limits;

   overriding
   procedure Register_Tests (T : in out Uncertain_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Cls_Limits'Access, "CLs limits replay");
      Register_Routine (T, Test_Cls_From_Q'Access, "cls_from_q reference");
      Register_Routine (T, Test_P_Value_From_Q'Access, "p_value_from_q");
      Register_Routine (T, Test_Discovery_P_Value'Access, "discovery_p_value");
      Register_Routine (T, Test_P_Value_Q_Tilde'Access, "p_value_q_tilde");
      Register_Routine (T, Test_Three_Input'Access, "three-input forms");
      Register_Routine (T, Test_Central_Interval'Access, "central_interval");
      Register_Routine (T, Test_Fc_Interval'Access, "fc_interval");
      Register_Routine (T, Test_Li_Ma_Z'Access, "li_ma_z reference");
      Register_Routine (T, Test_Lower_Limit'Access, "lower_limit");
      Register_Routine (T, Test_Lr_Discovery_Z'Access, "lr_discovery_z");
      Register_Routine (T, Test_Sidak'Access, "sidak_p_global");
      Register_Routine
        (T, Test_Poisson_And_Upper'Access, "poisson and upper_limit");
      Register_Routine (T, Test_Onoff'Access, "onoff_profile_b and onoff_q");
      Register_Routine (T, Test_Cases'Access, "correlated, seam, near limit");
   end Register_Tests;

   overriding
   function Name (T : Uncertain_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Uncertain");
   end Name;
end Uncertain_Tests;
