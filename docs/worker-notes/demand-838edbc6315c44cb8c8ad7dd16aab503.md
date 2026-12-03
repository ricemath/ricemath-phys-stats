Implement the authorized ctypes package over the existing C ABI.
Read the ABI, export order, fixture-result format and gate before writing wrappers.
Add failing package tests first, then implement and run focused checks and the full gate.
ABI confirmed: 60 numerical exports and three utilities; array outputs, no result structs or enum outputs. Initial package tests fail as expected before implementation.
