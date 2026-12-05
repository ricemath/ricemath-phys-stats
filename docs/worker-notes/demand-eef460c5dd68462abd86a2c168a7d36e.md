I will inspect the two listed lint sites and their current baselines.
I will preserve behavior and public APIs while removing any remaining findings.
I will run focused lint checks and the declared project gate.
Only task files, applicable baselines, and this required work record will change.
Confirmed S603 fails before changes; Go has no listed suppression or baseline entry. Replaced dynamic executable selection with an explicit Ruff command and removed its Python baseline pair; focused checks follow.
