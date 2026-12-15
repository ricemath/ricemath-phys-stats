Task: address the batch API post-check line budget finding.
Read the repository plan and rules before editing.
Preserve scalar equivalence and length-error tests while removing duplication.
Run the batch tests and declared project gate after the reduction.
Inspection: the task adds 473 budgeted lines; tests and API documentation repeat existing checks.
Refactored batch comparisons into one helper; all three focused tests pass in 0.03 seconds.
Reduced repeated docs and comparisons; batch tests still pass, and the page checker now needs no batch-specific change.
