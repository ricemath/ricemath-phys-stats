I will inspect the prior review failure and the repository lint instructions.
I will repair only the syntax/lint issue needed to run the fixture task gate.
I will check the exact asymptotic fixture rows and generator behavior before changing data.
I will run the focused checks and the declared gate, then record evidence.
The generator already contains the intended deep-tail multiplier, but two module constants are misindented and prevent parsing. I am fixing that syntax and will regenerate only if output changes outside the requested tolerance columns.
Lint now passes. The oracle packages are absent from this checkout's Python, so I am checking the repository gate and fixture manifest; I will not install dependencies or synthesize fixture rows.
No oracle interpreter is configured or available. The existing fixtures already have the requested deep-tail k multiplier; correcting the malformed comment altered the generator digest, so I will update only that digest in MANIFEST as the task explicitly permits, then run the full gate.
