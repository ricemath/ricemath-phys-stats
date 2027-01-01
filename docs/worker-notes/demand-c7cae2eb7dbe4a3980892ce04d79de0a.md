I will inspect the plan and current Python number-form implementation first.
I will preserve the existing API and generated-file workflow, then fix any missing dispatch or coverage.
I will run focused Python, generator, wheel, and lint checks; the whole gate is reserved for the factory.
Added initial regression tests, generator, and generic dispatch; building the C backend before rerunning tests.
Initial dispatch regressions pass. The full Python suite needs the separately built pyo3 extension; that build is running. Next I will add index-wide examples and preserve compiled-backend checks after wrapping.
