# How shoal relates to other Soroban security tools

shoal complements the tools below; it does not replace any of them. The Stellar docs list the main ones on their [security tools page](https://developers.stellar.org/docs/tools/developer-tools/security-tools).

| Tool | What it does | Where shoal differs |
|---|---|---|
| [Scout](https://github.com/CoinFabrik/scout-soroban) (CoinFabrik) | Static analysis of Soroban Rust source for known vulnerability patterns and best practices. | shoal does not read source. It runs the compiled pool and watches its books, so it catches logic bugs that no pattern describes, such as a same-token swap that overwrites a reserve. |
| [Certora Sunbeam](https://developers.stellar.org/docs/tools/developer-tools/security-tools) | Formal verification of compiled Soroban wasm against properties written in a Rust-embedded spec language. | Sunbeam proves properties a team writes for its own contract. shoal ships the hostile tokens and the AMM invariants ready-made, and needs no specs, only an adapter. |
| [Fuzzing with soroban-sdk](https://developers.stellar.org/docs/build/smart-contracts/example-contracts/fuzzing) | `cargo fuzz` harnesses that throw random inputs at a contract on the soroban-sdk test host. | A team writes its own harness and its own assertions. shoal supplies the adversarial counterparties (misbehaving token classes and two real SAC behaviors) and the invariants, and its fuzz mode replays from a seed. |
| Audits | Expert manual review. | shoal is a regression check a team can run on every build, in CI, between audits. |

What shoal is for: an AMM team that wants to know, before deployment and on every change, how its pool behaves when the token on the other side of `transfer` does not act like a well-behaved SEP-41 token.
