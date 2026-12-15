with Fixture_Reader;
with Ricemath_Phys_Stats.Float_Ops;

package body Fixture_Replay is

   use Fixture_Reader;

   use Ricemath_Phys_Stats;

   package Ops is new Ricemath_Phys_Stats.Float_Ops (Long_Float);

   function Cases (Path : String) return Case_Vectors.Vector is
      Data   : constant Table := Read (Path);
      Result : Case_Vectors.Vector;
      Number : Natural := 0;
   begin
      if Natural (Data.Columns.Length) /= 9 then
         --  Nine columns.
         raise Fixture_Error with Path & ": bad columns";
      end if;
      for Row of Data.Rows loop
         Number := Number + 1;
         declare
            C : Fixture_Case;
         begin
            C.Function_Name := Row (1);
            C.Label := Row (2);
            C.Args := Row (3);
            C.Index := Natural'Value (To_String (Row (4)));
            C.Error := Row (5);
            C.O := Parse_Float (To_String (Row (6)));
            C.Scale := Parse_Float (To_String (Row (7)));
            C.K := Parse_Float (To_String (Row (8)));
            C.X := Parse_Float (To_String (Row (9)));
            Result.Append (C);
         exception
            when Constraint_Error | Fixture_Error =>
               raise Fixture_Error
                 with Path & " row" & Number'Image & ": bad field";
         end;
      end loop;
      return Result;
   end Cases;

   function Error_Matches (Want : String; Got : Outcome) return Boolean is
      Prefix : constant String := "InvalidInput:";
   begin
      return
        Got.Failed
        and then (if Want = "NoValue"
                  then Got.Error.Kind = No_Value
                  else
                    Want'Length > Prefix'Length
                    and then Want
                               (Want'First .. Want'First + Prefix'Length - 1)
                             = Prefix
                    and then Got.Error.Kind = Invalid_Input
                    and then Image (Got.Error.Name)
                             = Want (Want'First + Prefix'Length .. Want'Last));
   end Error_Matches;

   function Replay
     (All_Cases : Case_Vectors.Vector; Function_Name : String) return Report
   is
      Result : Report;
      Last   : Unbounded_String;
      Got    : Outcome;
      procedure Fail (C : Fixture_Case; Why : String) is
      begin
         Result.Failures := Result.Failures + 1;
         Append
           (Result.Message,
            To_String (C.Label) & C.Index'Image & ": " & Why & ASCII.LF);
      end Fail;
      procedure Check_Value (C : Fixture_Case) is
         Bound : constant Long_Float := C.K * Epsilon * C.Scale;
      begin
         if C.Index + 1 > Got.Count then
            Fail (C, "no value");
            return;
         end if;
         declare
            Y : constant Long_Float := Got.Values (C.Index + 1);
         begin
            if Ops.Is_NaN (abs (Y - C.O)) or else abs (Y - C.O) > Bound then
               Fail (C, "route O: got" & Y'Image & " oracle" & C.O'Image);
            end if;
            if not Ops.Is_NaN (C.X)  --  "-" in column x: no route X.
              and then not (abs (Y - C.X) <= Bound + abs (C.X - C.O))
            then
               Fail (C, "route X: got" & Y'Image & " x" & C.X'Image);
            end if;
         end;
      end Check_Value;
   begin
      for C of All_Cases loop
         if To_String (C.Function_Name) = Function_Name then
            if Result.Rows = 0 or else Last /= C.Label then
               Got := Eval (C);
               Last := C.Label;
            end if;
            Result.Rows := Result.Rows + 1;
            if C.Error /= "-" then
               if not Error_Matches (To_String (C.Error), Got) then
                  Fail (C, "expected " & To_String (C.Error));
               end if;
            elsif Got.Failed then
               Fail (C, "unexpected error");
            else
               Check_Value (C);
            end if;
         end if;
      end loop;
      if Result.Rows = 0 then
         Result.Failures := 1;
         Result.Message := To_Unbounded_String ("no rows of " & Function_Name);
      end if;
      return Result;
   end Replay;

end Fixture_Replay;
