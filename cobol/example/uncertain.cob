       IDENTIFICATION DIVISION.
       PROGRAM-ID. UNCERTAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY "RMPHYS-STATUS.cpy".
       COPY "RMPHYS-DETAIL.cpy".
       COPY "RMPHYS-UNCERTAIN-DATA.cpy".
       01 SHOWN PIC -9.999999.
       01 INPUT-SHOWN PIC 9.
       01 REASON-TEXT PIC X(128).
       PROCEDURE DIVISION.
      *> 10 expected signal events on 100 expected background events,
      *> each known to about 10 percent. The inputs are independent.
           MOVE 10 TO RM-U-VALUE (1)
           MOVE 1 TO RM-U-STD-DEV (1)
           MOVE 100 TO RM-U-VALUE (2)
           MOVE 10 TO RM-U-STD-DEV (2)
           PERFORM RM-U-ASIMOV-DISCOVERY-Z
           PERFORM SHOW-FIRST-OUTPUT
      *> The same inputs with a correlation of 0.5 (row-major matrix).
           MOVE 1 TO RM-U-HAS-CORR
           MOVE 1 TO RM-U-CORR (1)
           MOVE 0.5 TO RM-U-CORR (2)
           MOVE 0.5 TO RM-U-CORR (3)
           MOVE 1 TO RM-U-CORR (4)
           PERFORM RM-U-ASIMOV-DISCOVERY-Z
           PERFORM SHOW-FIRST-OUTPUT
           MOVE 0 TO RM-U-HAS-CORR
      *> An exact input has standard deviation 0 and adds nothing.
           MOVE 0 TO RM-U-STD-DEV (1)
           MOVE 0 TO RM-U-STD-DEV (2)
           PERFORM RM-U-ASIMOV-DISCOVERY-Z
           PERFORM SHOW-FIRST-OUTPUT
      *> A probability of 0.01 known to 0.02 may lie below 0: near limit.
           MOVE 0.01 TO RM-U-VALUE (1)
           MOVE 0.02 TO RM-U-STD-DEV (1)
           PERFORM RM-U-Z-FROM-P
           PERFORM SHOW-FIRST-OUTPUT
           MOVE RM-U-OUT-NOTE (1) TO RM-U-NOTE-IN
           PERFORM RM-U-NOTE-TEXT-OF
           MOVE RM-U-NOTE-INPUT TO INPUT-SHOWN
           DISPLAY "note input " INPUT-SHOWN ": "
               FUNCTION TRIM(RM-U-NOTE-TEXT)
      *> A negative standard deviation is rejected and the program goes on.
           MOVE -1 TO RM-U-STD-DEV (1)
           PERFORM RM-U-Z-FROM-P
           UNSTRING RM-DETAIL-FIELD DELIMITED BY X"00" INTO REASON-TEXT
           DISPLAY "failed on " FUNCTION TRIM(REASON-TEXT)
           STOP RUN
           .
       SHOW-FIRST-OUTPUT.
           IF RM-U-RC NOT = RM-OK
               DISPLAY "call failed"
               MOVE 1 TO RETURN-CODE
               STOP RUN
           END-IF
           COMPUTE SHOWN ROUNDED = RM-U-OUT-VALUE (1)
           DISPLAY "value " SHOWN WITH NO ADVANCING
           COMPUTE SHOWN ROUNDED = RM-U-OUT-STD-DEV (1)
           DISPLAY " std_dev " SHOWN WITH NO ADVANCING
           COMPUTE SHOWN ROUNDED = RM-U-GRAD (1)
           DISPLAY " gradient " SHOWN
           .
       COPY "RMPHYS-UNCERTAIN.cpy".
