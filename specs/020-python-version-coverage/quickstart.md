# Quickstart: check the Python versions

Needs a uv release that knows Python 3.15 (`uv python list 3.15`); `uv self update` gets one.

## The suite on one version

```sh
UV_PYTHON=3.14 make -C python test
```

Expected: ruff, mypy and stubtest report no problem, and 1,174 tests pass. `python/.venv` is replaced by
one with that version; without `UV_PYTHON`, uv keeps the version that is there.

## The wheel and its metadata

```sh
uv build --wheel -o /tmp/s2rst-dist python
unzip -p /tmp/s2rst-dist/*.whl '*/METADATA' | grep 'Python ::'
```

Expected: one file named `…-cp39-abi3-…whl`, listing 3.9 to 3.15: the versions in the matrix of
`.github/workflows/test.yml`. It installs on each of them.

## On GitHub

A pull request shows seven checks, `python 3.9` to `python 3.15`.
