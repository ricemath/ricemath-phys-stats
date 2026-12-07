# pyrmphysstats

Physics counting statistics for Python 3.10 and later: asymptotic significances, Poisson
probabilities, CLs limits and Feldman-Cousins intervals, in double and single precision.
Every number is computed by the Rust crate `ricemath-phys-stats` through its C library,
which the platform wheel carries inside the package; the Python side uses only ctypes.

```sh
pip install pyrmphysstats
```

```python
import pyrmphysstats as stats

print(stats.normal_sf(3.0))
```

See `docs/python.md` in the repository for the full API, errors and thread behaviour.
Licensed under MIT OR Apache-2.0.
