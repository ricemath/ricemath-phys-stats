start: inspect state of coverage test/gate/docs vs task; finish gaps
10 forms still missing in Ada (tool output); writing them in ada/src uncertain pkg, then docs/gate
P_Value_Q_Tilde done+tested (29 AUnit pass). Next: 3-input forms need Max_Inputs 3; plain Ada lacks cls_values/cls_upper_limit/cls_expected_limits so those remain
added 3-input types + Gross_Vitells/Trials_Factor/Expected_Cls_Limit (build ok); testing
docs table + tests/ada_uncertain_docs.rs + changelog done; coverage test red for 5 remaining names (honest). trying asimov_discovery_z_unc
Asimov_Discovery_Z_Unc done. Remaining 4: fc_interval, cls_values, cls_upper_limit, cls_expected_limits (plain Ada lacks cls*; fc_interval 4 inputs)
final: stopping PARTIAL; 4 names remain (fc_interval, cls_values, cls_upper_limit, cls_expected_limits). Gate not run in full (time).
