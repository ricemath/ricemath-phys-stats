with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Phys_Stats;
with Ricemath_Phys_Stats.Z_Bi_Fc_Gauss;
--  SPARK_Mode is Off: tests compare IEEE float values.

package body Z_Bi_Fc_Gauss_Tests
  with SPARK_Mode => Off
is
   use AUnit.Assertions;
   use Ricemath_Phys_Stats;

   Data_File : constant String := "tests/data/z_bi_fc_gauss.tsv";

   --  The i-th field of S split at Sep (1-based).
   function Field (S : String; Sep : Character; I : Positive) return String is
      First : Positive := S'First;
      Stop  : Natural;
   begin
      for J in 2 .. I loop
         First := Ada.Strings.Fixed.Index (S, [1 => Sep], First) + 1;
      end loop;
      Stop := Ada.Strings.Fixed.Index (S, [1 => Sep], First);
      return S (First .. (if Stop = 0 then S'Last else Stop - 1));
   end Field;

   function Near (Got, Want, Rtol : Long_Float) return Boolean
   is (abs (Got - Want) < Rtol * Long_Float'Max (1.0, abs Want));

   generic
      type Real is digits <>;
      Label : String;
      Scale : Long_Float;  --  tolerance factor: 1 for f64, large for f32
   package Type_Tests is
      procedure Check;
   end Type_Tests;

   package body Type_Tests is
      package Z is new Ricemath_Phys_Stats.Z_Bi_Fc_Gauss (Real);

      function Num (S : String) return Real
      is (Real (Fixture_Reader.Parse_Float (S)));

      function Name_Of (E : Error) return String is (Image (E.Name));

      procedure Check_Rows is
         File  : Ada.Text_IO.File_Type;
         Rows  : Natural := 0;
         Wants : array (1 .. 4) of Natural := [others => 0];
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Data_File);
         while not Ada.Text_IO.End_Of_File (File) loop
            declare
               Line : constant String := Ada.Text_IO.Get_Line (File);
            begin
               if Line'Length > 0 and then Line (Line'First) /= '#' then
                  declare
                     Kind : constant String := Field (Line, ASCII.HT, 1);
                     Args : constant String := Field (Line, ASCII.HT, 2);
                     Vals : constant String := Field (Line, ASCII.HT, 3);
                     A1   : constant String := Field (Args, '|', 1);
                     A2   : constant String := Field (Args, '|', 2);
                     V1   : constant Long_Float :=
                       Fixture_Reader.Parse_Float (Field (Vals, ' ', 1));
                  begin
                     Rows := Rows + 1;
                     if Kind = "zbi" then
                        declare
                           On  : constant Natural :=
                             Natural (Fixture_Reader.Parse_Float (A1));
                           Off : constant Natural :=
                             Natural (Fixture_Reader.Parse_Float (A2));
                           Tau : constant Real :=
                             Num (Field (Args, '|', 3));
                           P   : constant Z.Result :=
                             Z.Onoff_P_Bi (On, Off, Tau);
                           Zr  : constant Z.Result :=
                             Z.Onoff_Z_Bi (On, Off, Tau);
                        begin
                           Wants (1) := Wants (1) + 1;
                           Assert (P.Success, Label & " p succeeds");
                           Assert
                             (abs (Long_Float (P.Value) - V1)
                              < 1.0E-11 * Scale * abs V1,
                              Label & " p " & Args);
                           if On = 0 then
                              Assert
                                (not Zr.Success
                                 and then Zr.Fault.Kind = No_Value,
                                 Label & " z of n_on = 0");
                           else
                              Assert (Zr.Success, Label & " z succeeds");
                              Assert
                                (Near
                                   (Long_Float (Zr.Value),
                                    Fixture_Reader.Parse_Float
                                      (Field (Vals, ' ', 2)),
                                    1.0E-11 * Scale),
                                 Label & " z " & Args);
                           end if;
                        end;
                     elsif Kind = "fcacc" or else Kind = "fcint" then
                        declare
                           Cl : constant Real := Num (A2);
                           R  : constant Z.Pair_Result :=
                             (if Kind = "fcacc"
                              then Z.Fc_Gauss_Acceptance (Num (A1), Cl)
                              else Z.Fc_Gauss_Interval (Num (A1), Cl));
                           Tl : constant Long_Float :=
                             (if Kind = "fcacc" then 1.0E-10 else 1.0E-9);
                        begin
                           Wants (2) := Wants (2) + 1;
                           Assert (R.Success, Label & " " & Kind & " " & Args);
                           Assert
                             (Near (Long_Float (R.Value (1)), V1, Tl * Scale)
                              and then
                                Near
                                  (Long_Float (R.Value (2)),
                                   Fixture_Reader.Parse_Float
                                     (Field (Vals, ' ', 2)),
                                   Tl * Scale),
                              Label & " " & Kind & " " & Args);
                        end;
                     end if;
                  end;
               end if;
            end;
         end loop;
         Ada.Text_IO.Close (File);
         Assert (Rows > 100 and then Wants (1) >= 20, Label & " rows read");
      end Check_Rows;

      procedure Check_Invalid is
         Bad : constant array (1 .. 3) of Real :=
           [0.0, -1.0, Real'Last * 4.0];
      begin
         for T of Bad loop
            Assert
              (not Z.Onoff_P_Bi (3, 3, T).Success
               and then Name_Of (Z.Onoff_P_Bi (3, 3, T).Fault) = "tau",
               Label & " p tau");
            Assert
              (Name_Of (Z.Onoff_Z_Bi (3, 3, T).Fault) = "tau",
               Label & " z tau");
         end loop;
         Assert
           (Name_Of (Z.Onoff_P_Bi (1_000_001, 3, 1.0).Fault) = "n_on",
            Label & " n_on");
         Assert
           (Name_Of (Z.Onoff_Z_Bi (3, 1_000_001, 1.0).Fault) = "n_off",
            Label & " n_off");
         Assert
           (Name_Of (Z.Fc_Gauss_Acceptance (-1.0, 0.9).Fault) = "m",
            Label & " m");
         Assert
           (Name_Of (Z.Fc_Gauss_Interval (0.0, 1.0).Fault) = "cl",
            Label & " cl");
         Assert
           (Name_Of (Z.Fc_Gauss_Interval_Sigma (1.0, 0.0, 0.9).Fault)
            = "sigma",
            Label & " sigma");
      end Check_Invalid;

      procedure Check is
      begin
         Check_Rows;
         Check_Invalid;
      end Check;
   end Type_Tests;

   package Long_Tests is new Type_Tests (Long_Float, "f64", 1.0);

   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Long_Tests.Check;
   end Test_Replay;

   overriding
   procedure Register_Tests (T : in out Z_Bi_Fc_Gauss_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine
        (T, Test_Replay'Access, "f64 z_bi and Gaussian Feldman-Cousins replay");
   end Register_Tests;

   overriding
   function Name (T : Z_Bi_Fc_Gauss_Case) return AUnit.Message_String
   is (AUnit.Format ("Z_bi and Gaussian Feldman-Cousins"));
end Z_Bi_Fc_Gauss_Tests;
