Plan: port src/fc_poisson.rs and src/limits.rs to Ada packages (fc_poisson, limits), modelled on existing counting/poisson packages and Go port; add tests and replay.
Plan: port fc_poisson and limits to Ada packages, modelled on counting; add replay test. Packages written; next build and tests.
Built and ran AUnit: 13 of 13 pass incl. new Fc_Limits replay (f64, f32). Not run: gnatformat check, full tools/gate.sh.
