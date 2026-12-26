Plan: Java already wraps ratio fns (throws on absent). Add Python, R, C# wrappers over C fns; absent upper -> status absent_limit; update READMEs. Reading how generated bindings work first.
py: _ratio.py added + registered; next tests, R, C#, docs
R wrapper+test written; need to build/run R test; then C#, docs
R+Python docs done; next C# wrapper
C# written; run dotnet test next
- 2026-12-26T00:35:06Z launcher: no commit for 60 s; 273 s elapsed. Files changed so far: csharp/README.md, csharp/src/RatioInterval.cs, csharp/tests/Program.cs, csharp/tests/RatioTests.cs, docs/worker-notes/demand-ea5efd41373440afa3ec7c7aca65bde3.md, python/README.md, python/pyrmathphysstats/__init__.py, python/pyrmathphysstats/_ratio.py, python/tests/test_ratio.py, r/R/physstats.R, r/README.md, r/man/physstats-functions.Rd.
All 4 langs done+tested; CHANGELOG, pages updated. Final: run check_pages, cargo tests for docs
Final: all focused tests pass (py 20, R 188, C# all, Java RatioTest+Compat, cargo coverage, check_pages). Whole gate not run.
