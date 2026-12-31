# Assistant function catalogue

`functions.json` describes each plain public function in `pyrmathphysstats`. The installed package
contains the same bytes in `pyrmathphysstats/assistant.json`. Forms such as `_f32` are listed under their
base function only when the Python package exports them. The Rust API also has forms that the Python
package does not export.

Summaries, inputs, outputs and examples follow [the function pages](../pages/functions.md). Source keys
refer to [the bibliography register](../bibliography/README.md). `definition` and `derivation` mean the
corresponding repository mathematics, rather than an unread see-also reference. The ratio derivation is
in [count-ratio.md](../expansion/count-ratio.md). No outside source was read for this catalogue.

The unit `1` denotes a pure number, including counts, probabilities, standardized significances and
likelihood statistics. `signal unit`, `measurement unit` and `common exposure unit` preserve the units
chosen by the caller; neither a physical unit nor a conversion is assumed. Outputs of tuples are listed
in their return order; record outputs use their actual field names. The two ratio functions accept their
optional method and priors positionally through `rest`; their examples omit those arguments and use the
exact method. An absent upper limit is represented by `null`, with `kind` equal to `absent_limit`.

Generate example results and the package copy with the compiled C library available:

```sh
PYTHONPATH=python python3 tools/check_assistant.py pyrmathphysstats --write
PYTHONPATH=python python3 tools/check_assistant.py pyrmathphysstats --self-test
PYTHONPATH=python python3 tools/check_assistant.py pyrmathphysstats
```

The questions in `questions.tsv` cover every group. If one fails to find its function in the first three
results, improve the description or its other names. Keep the question in ordinary user language.
