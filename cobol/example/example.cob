       IDENTIFICATION DIVISION.
       PROGRAM-ID. EXAMPLE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY "RMPHYS-STATUS.cpy".
       COPY "RMPHYS-DETAIL.cpy".
       01 SIGNAL-COUNT COMP-2 VALUE 10.
       01 BACKGROUND COMP-2 VALUE 100.
       01 BAD-BACKGROUND COMP-2 VALUE -1.
       01 Z COMP-2.
       01 Z-SHOWN PIC 9.999999.
       01 RC BINARY-LONG.
       01 KIND-PTR USAGE POINTER.
       01 FIELD-NAME PIC X(32).
       01 REASON-TEXT PIC X(128).
       LINKAGE SECTION.
       01 C-TEXT PIC X(32).
       PROCEDURE DIVISION.
      *> 10 expected signal events on 100 expected background events.
           CALL "rm_physstats_asimov_discovery_z"
               USING BY VALUE SIGNAL-COUNT BY VALUE BACKGROUND
                   BY REFERENCE Z BY REFERENCE RM-DETAIL
               RETURNING RC
           IF RC NOT = RM-OK
               DISPLAY "asimov_discovery_z failed"
               MOVE 1 TO RETURN-CODE
               STOP RUN
           END-IF
           COMPUTE Z-SHOWN ROUNDED = Z
           DISPLAY "z = " Z-SHOWN
      *> A negative background is rejected: a status comes back and the
      *> program goes on.
           CALL "rm_physstats_asimov_discovery_z"
               USING BY VALUE SIGNAL-COUNT BY VALUE BAD-BACKGROUND
                   BY REFERENCE Z BY REFERENCE RM-DETAIL
               RETURNING RC
           CALL "rm_physstats_error_kind_name" USING BY VALUE RC
               RETURNING KIND-PTR
           SET ADDRESS OF C-TEXT TO KIND-PTR
           UNSTRING C-TEXT DELIMITED BY X"00" INTO FIELD-NAME
           DISPLAY FUNCTION TRIM(FIELD-NAME) " " WITH NO ADVANCING
           UNSTRING RM-DETAIL-FIELD DELIMITED BY X"00" INTO FIELD-NAME
           UNSTRING RM-DETAIL-REASON DELIMITED BY X"00" INTO REASON-TEXT
           DISPLAY FUNCTION TRIM(FIELD-NAME) ": "
               FUNCTION TRIM(REASON-TEXT)
           STOP RUN
           .
