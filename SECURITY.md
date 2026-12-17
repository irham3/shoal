# Security policy

## Reporting a problem in shoal

Report security problems in shoal itself through GitHub's private vulnerability reporting: open the repository's **Security** tab and choose **Report a vulnerability**. Please do not open a public issue for them.

Useful reports name the crate or script, the version or commit, and a way to reproduce. You should get a first reply within a week.

In scope:

- the `shoal` CLI, including `shoal fetch` and `shoal zoo mint`
- the harness crates and the GitHub Action in this repository
- the release workflow and the published binaries

The zoo tokens and `fixtures/naive-pool` are broken on purpose. Their documented misbehavior is not a vulnerability. Never deploy them to mainnet.

## Findings shoal produces about other pools

If shoal reports a FAIL on a pool you do not maintain, tell that pool's team privately through their own security contact. Do not open an issue here or publish the result. shoal's maintainers do not act as a go-between for third-party disclosures.
