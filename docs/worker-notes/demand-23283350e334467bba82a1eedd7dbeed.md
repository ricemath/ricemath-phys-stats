Plan: add capi/tests/replay.rs only. One macro table (core path + C names + error-name to position table) generates a dispatch per type.
Each row calls core and C with separate buffers; Ok gives code 0 and equal bits; an error gives the table code, untouched out, field = core name.
Thread test: 4 functions, serial run then 4 scoped threads x 3 passes. A mutant test binds C normal_sf to core normal_cdf and expects a failure naming it.
