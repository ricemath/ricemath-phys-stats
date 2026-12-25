with Ada.Text_IO;
with Ricemath_Phys_Stats.Normal;
with Ricemath_Phys_Stats.Uncertain;

--  Plain literal calls and measured calls in one unit, with no qualification.

procedure Uncertain_Example is
   package Normal is new Ricemath_Phys_Stats.Normal (Long_Float);
   package Unc is new Ricemath_Phys_Stats.Uncertain (Long_Float);
   use Normal, Unc;

   Plain  : constant Normal.Result := Normal_Sf (1.0);
   Meas   : constant Measured_Result := Normal_Sf ((1.0, 0.1));
   Zp     : constant Measured_Result := Z_From_P ((0.9999, 0.0001));
   Disc   : constant Measured_Result :=
     Asimov_Discovery_Z ((5.0, 0.5), (2.0, 0.2));
   Bad    : constant Measured_Result := Normal_Sf ((1.0, -1.0));
   Failed : Boolean := False;

   procedure Check (Ok : Boolean; Label : String) is
   begin
      if not Ok then
         Ada.Text_IO.Put_Line ("FAIL " & Label);
         Failed := True;
      end if;
   end Check;
begin
   Check (Plain.Success and then Meas.Success, "success");
   Check (Meas.Value = Plain.Value, "plain bits");
   Check (abs (Meas.Std_Dev - 0.1 * 0.2419707245191434) < 1.0E-12, "sd");
   Check (Zp.Success and then Image (Zp.Note) = "near_limit: p", "note");
   Check (Disc.Success and then Disc.Count = 2, "asimov");
   Check (not Bad.Success, "bad std_dev");
   if Failed then
      raise Program_Error;
   end if;
   Ada.Text_IO.Put_Line ("uncertain_example ok");
end Uncertain_Example;
