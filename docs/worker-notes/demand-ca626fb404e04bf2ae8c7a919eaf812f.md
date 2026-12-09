# Worker notes: PHYSSTAT-NPM-PUBLISH-JOB-SAFE (revision 2)

- Plan: the gate failed on ruff lint of tools/check_npm_workflow.py (C901, PLR0912, ISC004, SIM108). Fix the code, not the baseline.
- Check: the workflow checker and its self-test already pass. Keep their behaviour.
- Next: split check() into small helpers, run ruff, run the checker, run tools/gate.sh.
- Last line will say what remains.
