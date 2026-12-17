# GitHub Action

Run shoal on every pull request that changes your pool. The job fails when any invariant check is a FAIL, and the Markdown report is added to the job summary.

```yaml
name: shoal

on: [pull_request]

permissions:
  contents: read

jobs:
  shoal:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - name: Build the pool
        run: stellar contract build   # or your own build step
      - uses: irham3/shoal@main         # pin to a commit SHA in real use
        with:
          adapter: balancer-v1
          target: target/wasm32v1-none/release/my_pool.wasm
```

## Inputs

| Input | Required | Default | Meaning |
|---|---|---|---|
| `adapter` | yes | | `balancer-v1`, `univ2-pair` or `naive-pool` |
| `target` | for real pools | | Path to the compiled pool wasm |
| `version` | no | empty | A release tag such as `v0.1.0` to download a prebuilt binary (Linux x64, macOS arm64). Empty builds shoal from the action's own source, which takes a few minutes the first time. |
| `report-dir` | no | `shoal-report` | Where `report.md` and `report.json` are written |
| `fail-on-findings` | no | `true` | Fail the step on any FAIL. GitHub drops a composite action's outputs when it fails, so set `false` if a later step needs the outputs. |

## Outputs

| Output | Meaning |
|---|---|
| `fail-root-causes` | Number of FAIL root causes |
| `report-json` | Path to the JSON report |
| `exit-code` | 0 with no FAIL, 1 with at least one FAIL, 2 on a usage error |

Outputs are set only when the step succeeds, so read them with `fail-on-findings: false`. Upload the reports with `actions/upload-artifact` if you want to keep them.

## Security

- Inputs reach the shell only as environment variables, never pasted into the script.
- A downloaded release is checked against the release's `SHA256SUMS` before it runs.
- The action needs no secrets and only `contents: read`. With `version` set it uses the job's `GITHUB_TOKEN` to read the public release.
- The harness runs the pool wasm in a local Soroban test host. It makes no network calls.

This repository runs the action on itself in `.github/workflows/action.yml`: the fixed Comet build must pass and the naive pool must fail.
