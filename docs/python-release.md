# Releasing pyrmathphysstats to PyPI

The workflow `.github/workflows/wheels.yml` builds the wheels and publishes them when a tag
`py-v<version>` is pushed. It uses PyPI trusted publishing: there is no token and no secret.

The Python version follows the crate version: `version` in `python/pyproject.toml` is the same as
`version` in the root `Cargo.toml`. The first PyPI release is 0.1.1, the same as the crate, and its
tag is `py-v0.1.1`. The gate fails when the two versions differ (`tools/check_versions.py`).

## Steps

1. Bump `version` in `python/pyproject.toml` (the publish job fails if it differs from the tag).
2. Merge the change to `main`.
3. Push the tag `py-v<version>` on `main`, for example `py-v0.1.1`. The tag `v*` of the Rust crate
   does not start this workflow.

## Trusted publisher (set up on PyPI once, before the first tag)

The PyPI project `pyrmathphysstats` must have a trusted publisher with these fields:

- PyPI project: `pyrmathphysstats`
- Owner: `ricemath`
- Repository: `ricemath-phys-stats`
- Workflow: `wheels.yml`
- Environment: `pypi`
