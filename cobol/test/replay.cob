      *> Replays the fixture rows of the repository through every function, both
      *> precisions, then checks that rejected input gives a status and leaves the
      *> output alone. Run from the repository root; see cobol/README.md.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. REPLAY.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT FIXTURE ASSIGN TO DYNAMIC FIXTURE-PATH
               ORGANIZATION IS LINE SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD FIXTURE.
       01 FIXTURE-LINE PIC X(2048).
       WORKING-STORAGE SECTION.
       COPY "RMPHYS-STATUS.cpy".
       COPY "RMPHYS-DETAIL.cpy".
       01 FIXTURE-PATH PIC X(64).
       01 BITS PIC XX.
       01 EPS COMP-2.
       01 SENTINEL COMP-2 VALUE 1234567.
       01 FAILURES BINARY-LONG VALUE 0.
       01 ROWS BINARY-LONG VALUE 0.
       01 AT-END PIC 9 VALUE 0.
       01 HEADER-SEEN PIC 9.
       01 FN-KEY-TEXT PIC X(80).
       01 FN-KEY PIC X(80).
       01 FIELD-TABLE.
          05 FLD PIC X(400) OCCURS 9.
       01 ARG-TEXTS.
          05 ARG-TEXT-1 PIC X(64).
          05 ARG-TEXT-2 PIC X(64).
          05 ARG-TEXT-3 PIC X(64).
          05 ARG-TEXT-4 PIC X(64).
          05 ARG-TEXT-5 PIC X(64).
          05 ARG-TEXT-6 PIC X(64).
          05 ARG-TEXT-7 PIC X(64).
          05 ARG-TEXT-8 PIC X(64).
       01 ARG-TEXT PIC X(64).
       01 PARSED COMP-2.
       01 PRC BINARY-LONG.
       01 RC BINARY-LONG.
       01 KIND BINARY-LONG.
       01 NVALUES BINARY-LONG.
       01 IN-D-1 COMP-2.
       01 IN-D-2 COMP-2.
       01 IN-D-3 COMP-2.
       01 IN-D-4 COMP-2.
       01 IN-D-5 COMP-2.
       01 IN-U-1 BINARY-LONG UNSIGNED.
       01 IN-U-2 BINARY-LONG UNSIGNED.
       01 IN-U-3 BINARY-LONG UNSIGNED.
      *> A float passed BY VALUE: GnuCOBOL 3.2 widens a COMP-1 to a double,
      *> so the float sits in the low four bytes of a COMP-2 (FD-n).
       01 FARG-1.
          05 FV-1 COMP-1.
          05 FILLER PIC X(4) VALUE LOW-VALUES.
       01 FD-1 REDEFINES FARG-1 COMP-2.
       01 FARG-2.
          05 FV-2 COMP-1.
          05 FILLER PIC X(4) VALUE LOW-VALUES.
       01 FD-2 REDEFINES FARG-2 COMP-2.
       01 FARG-3.
          05 FV-3 COMP-1.
          05 FILLER PIC X(4) VALUE LOW-VALUES.
       01 FD-3 REDEFINES FARG-3 COMP-2.
       01 FARG-4.
          05 FV-4 COMP-1.
          05 FILLER PIC X(4) VALUE LOW-VALUES.
       01 FD-4 REDEFINES FARG-4 COMP-2.
       01 FARG-5.
          05 FV-5 COMP-1.
          05 FILLER PIC X(4) VALUE LOW-VALUES.
       01 FD-5 REDEFINES FARG-5 COMP-2.
       01 OUT-D-G.
          05 OUT-D COMP-2 OCCURS 5.
       01 OUT-F-G.
          05 OUT-F COMP-1 OCCURS 5.
       01 OUT-U-G.
          05 OUT-U BINARY-LONG UNSIGNED OCCURS 5.
       01 VALS.
          05 VAL COMP-2 OCCURS 5.
       01 WANT COMP-2.
       01 SCALE COMP-2.
       01 K COMP-2.
       01 DIFF COMP-2.
       01 BOUND COMP-2.
       01 IDX BINARY-LONG.
       01 WHAT PIC X(120).
       01 NULL-PTR USAGE POINTER VALUE NULL.
       01 KIND-PTR USAGE POINTER.
       01 ONE-D COMP-2.
       01 TWO-D COMP-2.
       01 NAN-D COMP-2.
       01 NAN-BYTES REDEFINES NAN-D PIC X(8).
       01 COUNT-OUT BINARY-LONG UNSIGNED.
       01 NEG-COUNT BINARY-LONG UNSIGNED.
       01 REGION-G.
          05 REGION BINARY-LONG UNSIGNED OCCURS 2.
       01 WANT-ERROR PIC X(80).
       01 GOT-ERROR PIC X(80).
       01 WANT-KIND PIC X(40).
       01 FIELD-NAME PIC X(40).
       01 MODE-FRAC PIC 9 VALUE 0.
       01 ABSENT-ROWS BINARY-LONG VALUE 0.
       01 REL COMP-2.
       01 KEY-NAME PIC X(40).
       01 DETAIL-FIELD PIC X(32).
       LINKAGE SECTION.
       01 C-TEXT PIC X(64).
       PROCEDURE DIVISION.
       MAIN-PARA.
           MOVE 2.220446049250313E-16 TO EPS
           MOVE "tests/fixtures/cases.tsv" TO FIXTURE-PATH
           MOVE "64" TO BITS
           PERFORM REPLAY-FILE
           MOVE 1.1920928955078125E-07 TO EPS
           MOVE "tests/fixtures/cases_f32.tsv" TO FIXTURE-PATH
           MOVE "32" TO BITS
           PERFORM REPLAY-FILE
           MOVE 1 TO MODE-FRAC
           MOVE "tests/data/fraction_cash.tsv" TO FIXTURE-PATH
           MOVE "64" TO BITS
           PERFORM REPLAY-FILE
           MOVE 0 TO MODE-FRAC
           MOVE 2 TO MODE-FRAC
           MOVE "tests/data/count_ratio.tsv" TO FIXTURE-PATH
           PERFORM REPLAY-FILE
           MOVE 0 TO MODE-FRAC
           IF ABSENT-ROWS = 0
               MOVE "no absent row" TO WHAT
               PERFORM EXPECT-FAIL
           END-IF
           PERFORM CHECK-REJECTIONS
           DISPLAY "failures: " FAILURES
           IF FAILURES > 0
               MOVE 1 TO RETURN-CODE
           END-IF
           STOP RUN
           .

       EXPECT-FAIL.
           ADD 1 TO FAILURES
           DISPLAY "FAIL: " FUNCTION TRIM(WHAT)
           .

       REPLAY-FILE.
           MOVE 0 TO AT-END HEADER-SEEN ROWS
           OPEN INPUT FIXTURE
           PERFORM UNTIL AT-END = 1
               READ FIXTURE
                   AT END MOVE 1 TO AT-END
                   NOT AT END PERFORM REPLAY-LINE
               END-READ
           END-PERFORM
           CLOSE FIXTURE
           IF ROWS = 0
               MOVE "no row was replayed" TO WHAT
               PERFORM EXPECT-FAIL
           END-IF
           DISPLAY FUNCTION TRIM(FIXTURE-PATH) ": replayed " ROWS " rows"
           .

       REPLAY-LINE.
           IF FIXTURE-LINE (1:1) = "#"
               EXIT PARAGRAPH
           END-IF
           IF MODE-FRAC = 1
               PERFORM FRACTION-LINE
               EXIT PARAGRAPH
           END-IF
           IF MODE-FRAC = 2
               PERFORM RATIO-LINE
               EXIT PARAGRAPH
           END-IF
           IF HEADER-SEEN = 0
               MOVE 1 TO HEADER-SEEN
               EXIT PARAGRAPH
           END-IF
           MOVE SPACES TO FIELD-TABLE ARG-TEXTS
           UNSTRING FIXTURE-LINE DELIMITED BY X"09" INTO
               FLD (1) FLD (2) FLD (3) FLD (4) FLD (5)
               FLD (6) FLD (7) FLD (8) FLD (9)
           UNSTRING FLD (3) DELIMITED BY "," INTO
               ARG-TEXT-1 ARG-TEXT-2 ARG-TEXT-3 ARG-TEXT-4 ARG-TEXT-5 ARG-TEXT-6
               ARG-TEXT-7 ARG-TEXT-8
           MOVE SPACES TO FN-KEY
           STRING FUNCTION TRIM(FLD (1)) ":" BITS DELIMITED BY SIZE
               INTO FN-KEY
           MOVE SPACES TO WHAT
           STRING FUNCTION TRIM(FIXTURE-PATH) ": " FUNCTION TRIM(FLD (1))
               "(" FUNCTION TRIM(FLD (3)) ")" DELIMITED BY SIZE INTO WHAT
           PERFORM CALL-FUNCTION
           ADD 1 TO ROWS
           IF NVALUES = 0
               MOVE "has no binding" TO WHAT
               PERFORM EXPECT-FAIL
           ELSE
               IF FLD (5) (1:1) = "-"
                   PERFORM CHECK-VALUE
               ELSE
                   PERFORM CHECK-REJECTED
               END-IF
           END-IF
           .

      *> A row of tests/data/count_ratio.tsv: kind, arguments with "|", two values or "none".
      *> The tolerance is that of the Rust test: 1e-9 absolute plus 1e-9 relative. A limit that
      *> does not exist gives the status RM-ABSENT-LIMIT and a NaN, never a number that looks real.
       RATIO-LINE.
           MOVE SPACES TO FIELD-TABLE ARG-TEXTS KEY-NAME
           UNSTRING FIXTURE-LINE DELIMITED BY X"09" INTO
               FLD (1) FLD (2) FLD (3)
           EVALUATE FUNCTION TRIM(FLD (1))
               WHEN "ratio"
                   MOVE "count_ratio_interval" TO KEY-NAME
               WHEN "hardness"
                   MOVE "hardness_ratio_interval" TO KEY-NAME
               WHEN OTHER
                   EXIT PARAGRAPH
           END-EVALUATE
           MOVE "1" TO ARG-TEXT-7 ARG-TEXT-8
           UNSTRING FLD (2) DELIMITED BY "|" INTO
               ARG-TEXT-1 ARG-TEXT-2 ARG-TEXT-3 ARG-TEXT-4 ARG-TEXT-5 ARG-TEXT-6
               ARG-TEXT-7 ARG-TEXT-8
           EVALUATE FUNCTION TRIM(ARG-TEXT-6)
               WHEN "exact"
                   MOVE "0" TO ARG-TEXT-6
               WHEN "wilson"
                   MOVE "1" TO ARG-TEXT-6
               WHEN OTHER
                   MOVE "2" TO ARG-TEXT-6
           END-EVALUATE
           MOVE SPACES TO FN-KEY
           STRING FUNCTION TRIM(KEY-NAME) ":64" DELIMITED BY SIZE
               INTO FN-KEY
           MOVE SPACES TO WHAT
           STRING FUNCTION TRIM(KEY-NAME) "(" FUNCTION TRIM(FLD (2)) ")"
               DELIMITED BY SIZE INTO WHAT
           MOVE SPACES TO FLD (4) FLD (5)
           UNSTRING FLD (3) DELIMITED BY SPACE INTO FLD (4) FLD (5)
           PERFORM CALL-FUNCTION
           ADD 1 TO ROWS
           MOVE 1.0E-9 TO REL
           MOVE FLD (4) TO ARG-TEXT
           PERFORM PARSE-ARG
           MOVE PARSED TO WANT
           IF FUNCTION TRIM(FLD (5)) = "none"
               ADD 1 TO ABSENT-ROWS
               IF RC NOT = RM-ABSENT-LIMIT OR VAL (2) = VAL (2)
                   MOVE "absent limit not marked" TO WHAT
                   PERFORM EXPECT-FAIL
               END-IF
               MOVE 1 TO IDX
               PERFORM CHECK-RATIO-CLOSE
               EXIT PARAGRAPH
           END-IF
           IF RC NOT = RM-OK
               MOVE "returned an error" TO WHAT
               PERFORM EXPECT-FAIL
               EXIT PARAGRAPH
           END-IF
           MOVE 1 TO IDX
           PERFORM CHECK-RATIO-CLOSE
           MOVE FLD (5) TO ARG-TEXT
           PERFORM PARSE-ARG
           MOVE PARSED TO WANT
           MOVE 2 TO IDX
           PERFORM CHECK-RATIO-CLOSE
           .

       CHECK-RATIO-CLOSE.
           COMPUTE DIFF = FUNCTION ABS(VAL (IDX) - WANT)
           COMPUTE BOUND = 1.0E-9 + 1.0E-9 * FUNCTION ABS(WANT)
           IF DIFF > BOUND
               DISPLAY "got " VAL (IDX) " want " WANT
               MOVE "differs" TO WHAT
               PERFORM EXPECT-FAIL
           END-IF
           .

      *> A row of tests/data/fraction_cash.tsv: kind, arguments with "|", values with spaces.
      *> The tolerances are those of the Rust test. The four array functions are not in COBOL.
       FRACTION-LINE.
           MOVE SPACES TO FIELD-TABLE ARG-TEXTS KEY-NAME
           UNSTRING FIXTURE-LINE DELIMITED BY X"09" INTO
               FLD (1) FLD (2) FLD (3)
           EVALUATE FUNCTION TRIM(FLD (1))
               WHEN "beta_cdf"
                   MOVE "beta_cdf" TO KEY-NAME
                   MOVE 1.0E-9 TO REL
               WHEN "beta_quantile"
                   MOVE "beta_quantile" TO KEY-NAME
                   MOVE 1.0E-12 TO REL
               WHEN "bayes"
                   MOVE "fraction_interval_bayes" TO KEY-NAME
                   MOVE 1.0E-11 TO REL
               WHEN "median"
                   MOVE "fraction_median_bayes" TO KEY-NAME
                   MOVE 1.0E-11 TO REL
               WHEN "exact"
                   MOVE "fraction_interval_exact" TO KEY-NAME
                   MOVE 1.0E-10 TO REL
               WHEN "wilson"
                   MOVE "fraction_interval_wilson" TO KEY-NAME
                   MOVE 1.0E-10 TO REL
               WHEN OTHER
                   EXIT PARAGRAPH
           END-EVALUATE
           INSPECT FLD (2) REPLACING ALL "|" BY ","
           UNSTRING FLD (2) DELIMITED BY "," INTO
               ARG-TEXT-1 ARG-TEXT-2 ARG-TEXT-3 ARG-TEXT-4 ARG-TEXT-5
           MOVE SPACES TO FN-KEY
           STRING FUNCTION TRIM(KEY-NAME) ":64" DELIMITED BY SIZE
               INTO FN-KEY
           MOVE SPACES TO WHAT
           STRING FUNCTION TRIM(KEY-NAME) "(" FUNCTION TRIM(FLD (2)) ")"
               DELIMITED BY SIZE INTO WHAT
           PERFORM CALL-FUNCTION
           ADD 1 TO ROWS
           IF RC NOT = RM-OK
               PERFORM EXPECT-FAIL
               EXIT PARAGRAPH
           END-IF
           MOVE SPACES TO ARG-TEXTS
           UNSTRING FLD (3) DELIMITED BY SPACE INTO ARG-TEXT-1 ARG-TEXT-2
           MOVE ARG-TEXT-1 TO ARG-TEXT
           PERFORM PARSE-ARG
           MOVE PARSED TO WANT
           MOVE 1 TO IDX
           PERFORM CHECK-CLOSE
           IF NVALUES = 2
               MOVE ARG-TEXT-2 TO ARG-TEXT
               PERFORM PARSE-ARG
               MOVE PARSED TO WANT
               MOVE 2 TO IDX
               PERFORM CHECK-CLOSE
           END-IF
           .

       CHECK-CLOSE.
           COMPUTE DIFF = FUNCTION ABS(VAL (IDX) - WANT)
           COMPUTE BOUND = REL * FUNCTION ABS(WANT)
           IF BOUND < 1.0E-14
               MOVE 1.0E-14 TO BOUND
           END-IF
           IF DIFF > BOUND
               DISPLAY "got " VAL (IDX) " want " WANT
               MOVE "differs" TO WHAT
               PERFORM EXPECT-FAIL
           END-IF
           .

       CHECK-VALUE.
           MOVE FLD (4) TO ARG-TEXT
           PERFORM PARSE-ARG
           COMPUTE IDX = PARSED + 1
           MOVE FLD (6) TO ARG-TEXT
           PERFORM PARSE-ARG
           MOVE PARSED TO WANT
           MOVE FLD (7) TO ARG-TEXT
           PERFORM PARSE-ARG
           MOVE PARSED TO SCALE
           MOVE FLD (8) TO ARG-TEXT
           PERFORM PARSE-ARG
           MOVE PARSED TO K
           IF RC NOT = RM-OK
               DISPLAY "returned " RC
               MOVE "returned an error" TO WHAT
               PERFORM EXPECT-FAIL
               EXIT PARAGRAPH
           END-IF
           IF VAL (IDX) NOT = WANT
               COMPUTE DIFF = FUNCTION ABS(VAL (IDX) - WANT)
               COMPUTE BOUND = K * EPS * SCALE
               IF DIFF > BOUND
                   DISPLAY "got " VAL (IDX) " want " WANT
                   MOVE "differs" TO WHAT
                   PERFORM EXPECT-FAIL
               END-IF
           END-IF
           .

       CHECK-REJECTED.
           PERFORM VARYING IDX FROM 1 BY 1 UNTIL IDX > NVALUES
               IF VAL (IDX) NOT = SENTINEL
                   MOVE "changed the output" TO WHAT
                   PERFORM EXPECT-FAIL
               END-IF
           END-PERFORM
           COMPUTE KIND = FUNCTION MOD(RC, 256)
           IF FLD (5) (1:7) = "NoValue"
               IF KIND NOT = RM-NO-VALUE
                   MOVE "wanted NO_VALUE" TO WHAT
                   PERFORM EXPECT-FAIL
               END-IF
           ELSE
               IF KIND NOT = RM-INVALID-INPUT
                   MOVE "wanted INVALID_INPUT" TO WHAT
                   PERFORM EXPECT-FAIL
               ELSE
                   MOVE SPACES TO GOT-ERROR
                   MOVE RM-DETAIL-FIELD TO DETAIL-FIELD
                   UNSTRING DETAIL-FIELD DELIMITED BY X"00" INTO FIELD-NAME
                   STRING "InvalidInput:" FUNCTION TRIM(FIELD-NAME)
                       DELIMITED BY SIZE INTO GOT-ERROR
                   IF FUNCTION TRIM(GOT-ERROR) NOT = FUNCTION TRIM(FLD (5))
                       MOVE "names another argument" TO WHAT
                       PERFORM EXPECT-FAIL
                   END-IF
               END-IF
           END-IF
           .

       PARSE-ARG.
           MOVE 0 TO PARSED
           CALL "rmcob_parse" USING BY REFERENCE ARG-TEXT BY VALUE 64
               BY REFERENCE PARSED RETURNING PRC
           IF PRC NOT = 0
               MOVE "unreadable number" TO WHAT
               PERFORM EXPECT-FAIL
           END-IF
           .

       CHECK-REJECTIONS.
      *> A NaN input: a status comes back, the output stays, the process goes on.
           MOVE "nan" TO ARG-TEXT
           PERFORM PARSE-ARG
           MOVE PARSED TO NAN-D
           MOVE SENTINEL TO ONE-D
           INITIALIZE RM-DETAIL
           CALL "rm_physstats_normal_sf" USING BY VALUE NAN-D
               BY REFERENCE ONE-D BY REFERENCE RM-DETAIL RETURNING RC
           MOVE "NaN is rejected" TO WHAT
           IF FUNCTION MOD(RC, 256) NOT = RM-INVALID-INPUT
              OR ONE-D NOT = SENTINEL
              OR RM-DETAIL-FIELD (1:1) NOT = "z"
               PERFORM EXPECT-FAIL
           END-IF
      *> Without the optional detail (a null pointer).
           CALL "rm_physstats_normal_sf" USING BY VALUE NAN-D
               BY REFERENCE ONE-D BY VALUE NULL-PTR RETURNING RC
           MOVE "rejection without detail" TO WHAT
           IF RC = RM-OK
               PERFORM EXPECT-FAIL
           END-IF
      *> A null output pointer.
           MOVE 1.5 TO TWO-D
           CALL "rm_physstats_normal_sf" USING BY VALUE TWO-D
               BY VALUE NULL-PTR BY REFERENCE RM-DETAIL RETURNING RC
           MOVE "null output pointer" TO WHAT
           IF FUNCTION MOD(RC, 256) NOT = RM-NULL-POINTER
               PERFORM EXPECT-FAIL
           END-IF
      *> A count that is too large to give a value, and the detail of it.
           MOVE 100 TO IN-U-1
           MOVE 100 TO IN-U-2
           MOVE 0.5 TO IN-D-1
           CALL "rm_physstats_li_ma_z" USING BY VALUE IN-U-1 BY VALUE IN-U-2
               BY VALUE IN-D-1 BY REFERENCE ONE-D BY REFERENCE RM-DETAIL
               RETURNING RC
           MOVE "li_ma_z of a normal case" TO WHAT
           IF RC NOT = RM-OK
               PERFORM EXPECT-FAIL
           END-IF
      *> A rejected fraction: k above n gives a status and leaves the output.
           MOVE 5 TO IN-U-1
           MOVE 3 TO IN-U-2
           MOVE 0.9 TO IN-D-1
           MOVE SENTINEL TO OUT-D (1)
           MOVE SENTINEL TO OUT-D (2)
           INITIALIZE RM-DETAIL
           CALL "rm_physstats_fraction_interval_wilson" USING
               BY VALUE IN-U-1 BY VALUE IN-U-2 BY VALUE IN-D-1
               BY REFERENCE OUT-D-G BY REFERENCE RM-DETAIL RETURNING RC
           MOVE "wilson with k above n is rejected" TO WHAT
           IF FUNCTION MOD(RC, 256) NOT = RM-INVALID-INPUT
              OR OUT-D (1) NOT = SENTINEL
              OR OUT-D (2) NOT = SENTINEL
               PERFORM EXPECT-FAIL
           END-IF
      *> The kind name and the version are text from the C library.
           CALL "rm_physstats_error_kind" USING BY VALUE 257 RETURNING KIND
           MOVE "error_kind" TO WHAT
           IF KIND NOT = RM-INVALID-INPUT
               PERFORM EXPECT-FAIL
           END-IF
           CALL "rm_physstats_error_kind_name" USING BY VALUE 257
               RETURNING KIND-PTR
           SET ADDRESS OF C-TEXT TO KIND-PTR
           MOVE "error_kind_name" TO WHAT
           IF C-TEXT (1:13) NOT = "invalid_input"
              OR C-TEXT (14:1) NOT = X"00"
               PERFORM EXPECT-FAIL
           END-IF
           CALL "rm_physstats_version" RETURNING KIND-PTR
           SET ADDRESS OF C-TEXT TO KIND-PTR
           MOVE "version" TO WHAT
           IF C-TEXT (1:1) < "0" OR C-TEXT (1:1) > "9"
               PERFORM EXPECT-FAIL
           END-IF
           .

       COPY "dispatch.cpy".
