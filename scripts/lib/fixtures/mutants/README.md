# Mutation gate fixtures

`outcomes-relay-survivor.json` is a real `mutants.out/outcomes.json`, trimmed to the fields the gate reads
(per outcome: `scenario`, `summary`; per mutant: name, package, file, function, span, replacement, genre).
It was recorded on 2026-11-29 with **cargo-mutants 27.1.0** (`cargo_mutants_version` in the file):

```
cargo mutants -p guardedsleep-relay --file crates/guardedsleep-relay/src/limiter.rs --timeout 60
```

It has 5 survivors in `RateLimiter` of `limiter.rs` (a finding about the relay, not part of the fixture).
The other `outcomes-*.json` files are hand-derived from it: package and path rewritten to
`guardedsleep-core` or `guardedsleep-sim`, survivors filtered, and (`two-survivors`) the second survivor
moved into the same function as the first. `just test` never runs cargo-mutants.
