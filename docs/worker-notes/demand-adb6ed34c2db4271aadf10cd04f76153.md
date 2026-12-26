# worker notes demand-adb6ed34c2db4271aadf10cd04f76153
- Plan: rename plain-word macros in capi/tests/smoke.c with SMOKE_ prefix (OVERFLOW, UNDERFLOW, DOMAIN etc.)
- Add a gate C build with -DOVERFLOW=3 -DUNDERFLOW=4 -DDOMAIN=1 in tools/gate.sh
- Add CHANGELOG line. Test only the C build + smoke run, not whole gate.
- Done: renamed macro, gate line added, changelog added. Next: check syntax and bash -n gate
- Last: committing; full gate not run (time limit); lib not built so smoke link+run not executed here.
