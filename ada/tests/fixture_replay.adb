with Ada.Strings.Fixed;

with Fixture_Reader;
with Ricemath_Phys_Stats.Float_Ops;

package body Fixture_Replay is

   use Fixture_Reader;
   use Ricemath_Phys_Stats;

   package Ops is new Ricemath_Phys_Stats.Float_Ops (Long_Float);

   Columns : constant String :=
     "function" & ASCII.HT & "case" & ASCII.HT & "args" & ASCII.HT & "index"
     & ASCII.HT & "error" & ASCII.HT & "o" & ASCII.HT & "scale" & ASCII.HT
     & "k" & ASCII.HT & "x";

   function Fixture_Name (Is_Float : Boolean) return String
   is (if Is_Float then "cases_f32.tsv" else "cases.tsv");

   function Arg (C : Fixture_Case; I : Positive) return Long_Float is
   begin
      if I <= Natural (C.Args.Length) then
         return Parse_Float (To_String (C.Args (I)));
      end if;
      return Ops.Not_A_Number;
   exception
      when Fixture_Error =>
         return Ops.Not_A_Number;
   end Arg;

   function Count (C : Fixture_Case; I : Positive) return Natural is
   begin
      if I <= Natural (C.Args.Length) then
         return Natural'Value (To_String (C.Args (I)));
      end if;
      return Natural'Last;
   exception
      when Constraint_Error =>
         return Natural'Last;
   end Count;

   function Cases (Path : String) return Case_Vectors.Vector is
      Data   : constant Table := Read (Path);
      Result : Case_Vectors.Vector;
      Joined : Unbounded_String;
      Number : Natural := 0;
   begin
      for Name of Data.Columns loop
         if Joined /= Null_Unbounded_String then
            Append (Joined, ASCII.HT);
         end if;
         Append (Joined, Name);
      end loop;
      if To_String (Joined) /= Columns then
         raise Fixture_Error with Path & ": bad columns";
      end if;
      for Row of Data.Rows loop
         Number := Number + 1;
         declare
            C : Fixture_Case;
         begin
            C.Function_Name := Row (1);
            C.Label := Row (2);
            if To_String (Row (3)) /= "-" then
               C.Args := Split (To_String (Row (3)), ',');
            end if;
            C.Index := Natural'Value (To_String (Row (4)));
            C.Error := Row (5);
            C.O := Parse_Float (To_String (Row (6)));
            C.Scale := Parse_Float (To_String (Row (7)));
            C.K := Parse_Float (To_String (Row (8)));
            C.Has_X := To_String (Row (9)) /= "-";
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
      if not Got.Failed then
         return False;
      elsif Want'Length > Prefix'Length
        and then Want (Want'First .. Want'First + Prefix'Length - 1) = Prefix
      then
         return
           Got.Error.Kind = Invalid_Input
           and then Image (Got.Error.Name)
                    = Want (Want'First + Prefix'Length .. Want'Last);
      end if;
      return Want = "NoValue" and then Got.Error.Kind = No_Value;
   end Error_Matches;

   function Replay
     (All_Cases : Case_Vectors.Vector; Function_Name : String) return Report
   is
      Result : Report;
      Last   : Unbounded_String;
      Got    : Outcome;
      Fresh  : Boolean := True;

      procedure Fail (C : Fixture_Case; Why : String) is
      begin
         Result.Failures := Result.Failures + 1;
         Append
           (Result.Message,
            To_String (C.Label) & " index=" & Ada.Strings.Fixed.Trim
              (C.Index'Image, Ada.Strings.Left) & ": " & Why & ASCII.LF);
      end Fail;

      procedure Check_Value (C : Fixture_Case) is
         Unit  : constant Long_Float := Epsilon * C.Scale;
         Bound : constant Long_Float := C.K * Unit;
      begin
         if C.Index + 1 > Got.Count then
            Fail (C, "no value");
            return;
         end if;
         declare
            Y   : constant Long_Float := Got.Values (C.Index + 1);
            Err : constant Long_Float := abs (Y - C.O);
         begin
            if Unit > 0.0 and then Err / Unit > Result.Worst then
               Result.Worst := Err / Unit;
            end if;
            if Ops.Is_NaN (Err) or else Err > Bound then
               Fail (C, "route O: got" & Y'Image & " oracle" & C.O'Image);
            end if;
            if C.Has_X then
               Result.X_Rows := Result.X_Rows + 1;
               if Ops.Is_NaN (abs (Y - C.X))
                 or else abs (Y - C.X) > Bound + abs (C.X - C.O)
               then
                  Fail (C, "route X: got" & Y'Image & " x" & C.X'Image);
               end if;
            end if;
         end;
      end Check_Value;
   begin
      for C of All_Cases loop
         if To_String (C.Function_Name) = Function_Name then
            Result.Rows := Result.Rows + 1;
            if Fresh or else Last /= C.Label then
               Got := Eval (C);
               Last := C.Label;
               Fresh := False;
            end if;
            if To_String (C.Error) /= "-" then
               Result.Error_Rows := Result.Error_Rows + 1;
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
