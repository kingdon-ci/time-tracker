# A HTTP python component using componentize-py

## Installing the requirements

Building this component needs the `componentize-py` CLI and `spin-sdk`. They are
installed into a uv-managed virtualenv at
`legacy/spin-app/time-tracker-service/.venv` (created by `make spin-deps`, which
the Spin Make targets run automatically):

```bash
make spin-deps
```

Equivalent manual steps:

```bash
uv venv .venv --python 3.12
uv pip install --python .venv -r api/requirements.txt
```

`componentize-py` finds the app's dependencies through `VIRTUAL_ENV`, so the
virtualenv must be active when Spin runs the build command (the Make targets do
this for you).

## Building and Running

```
spin up --build
```
