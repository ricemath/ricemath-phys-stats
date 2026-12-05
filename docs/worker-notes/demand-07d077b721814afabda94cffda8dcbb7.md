I will inspect the repository plan and XLL load harness to identify the failing gate behavior.
I will reproduce the failure with focused XLL tests before making a scoped fix.
I will preserve the ABI and repository guardrails, then run the declared project gate.
The harness hides the Windows loader error; I added the error code and am reproducing with the exact XLL gate steps.
PE import inspection found libgcc_s_seh-1.dll only in the XLL; the gate supplies no such DLL. I changed its link to static GCC support and retained loader diagnostics.
Wine cannot create its server directory in the sandbox; writable environment overrides and an isolated mount attempt failed. Cross-build and lint remain available.
