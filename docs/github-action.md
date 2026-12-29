# GitHub Action

Run shoal on every pull request that changes your pool. The job fails on any FAIL, and the report appears in the job summary.

```yaml
name: shoal

on: [pull_request]

permissions:
  contents: read

jobs:
  shoal:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v7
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
| `adapter` | yes | | `balancer-v1`, `univ2-pair`, `curve-stableswap`, `aquarius`, `stellar-example` or `naive-pool` |
| `target` | except for `naive-pool` | | Path to the compiled pool wasm, relative to the workspace |
| `layout` | no | `50/50` | `50/50`, `80/20` (balancer-v1) or `3x33` (balancer-v1 and curve-stableswap) |
| `version` | no | empty | A release tag such as `v0.5.0` to download a prebuilt binary (Linux and macOS). Empty builds shoal from the action's own source, which takes a few minutes the first time. |
| `report-dir` | no | `shoal-report` | Where `report.md` and `report.json` are written |

## Outputs

| Output | Meaning |
|---|---|
| `fail-root-causes` | Number of FAIL root causes |
| `report-json` | Path to the JSON report |
| `exit-code` | 0 with no FAIL, 1 with at least one FAIL, 2 on a usage error or when nothing was checked |

Outputs are set even when the step fails, so a later step with `if: always()` can read them. Upload the reports with `actions/upload-artifact` if you want to keep them.

## Security

- Inputs reach the shell only as environment variables, never pasted into the script.
- A downloaded release is checked against the release's `SHA256SUMS` before it runs.
- The action needs no secrets and only `contents: read`. With `version` set it uses the job's `GITHUB_TOKEN` to read the public release.
- The harness runs the pool wasm in a local Soroban test host. It makes no network calls.

This repository runs the action on itself in `.github/workflows/action.yml`: the fixed Comet build must pass and the naive pool must fail.
