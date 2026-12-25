# Go and Rust on real codebases

> Historical timings. These runs predate the move to explicit patterns. The findings table reflects the reviewed policy.

`safety-web` from both engines on [VS Code](https://github.com/microsoft/vscode/tree/318fc67206a84e1fa2851e8ae97cb1fbc40890c9) and [Angular](https://github.com/angular/angular/tree/70ea353a47673476d46724308220a7db1747e77d). Measured 2026-12-25 on an Apple M2 (8 cores, 24 GB). Medians of 7 runs with 8 jobs, alternating engines, after one discarded round. Files were in the page cache.

| Corpus | Run | Files | Go | Rust | Go / Rust | Go memory | Rust memory |
|---|---|---:|---:|---:|---:|---:|---:|
| VS Code | syntax | 15,404 | 0.94 s | 0.45 s | 2.1× | 1.2 GB | 0.37 GB |
| VS Code | typed | 11,747 | 2.01 s | 0.99 s | 2.0× | 3.9 GB | 2.1 GB |
| Angular | syntax | 6,406 | 0.20 s | 0.15 s | 1.4× | 0.17 GB | 0.06 GB |
| Angular | typed | 3,099 | 0.26 s | 0.15 s | 1.8× | 0.56 GB | 0.29 GB |

- **The rules cost little.** On VS Code the full policy takes about 10% longer than a query that matches nothing. On Angular there is no measurable difference. Parsing and visiting dominate.
- **With one job**, syntax runs take 3.7 s against 1.5 s on VS Code and 0.67 s against 0.33 s on Angular (medians of 2 runs).
- **There is no fair one-job typed number.** tsrs keeps using other cores with `-jobs 1`. Compare CPU time instead: 7.3 s against 5.5 s on VS Code.

## Findings and fixes

Both engines report the same numbers. These counts come from the follow-up comparison after reviewing the fixes. The timing samples above predate that review.

| Corpus | Run | Findings | Automatic fix | Suggested fix | Manual | Skipped candidates |
|---|---|---:|---:|---:|---:|---:|
| VS Code | syntax | 253 | 0 | 0 | 253 | 28,272 |
| VS Code | typed | 361 | 0 | 94 | 267 | 7,013 |
| Angular | syntax | 136 | 0 | 0 | 136 | 5,350 |
| Angular | typed | 108 | 0 | 24 | 84 | 434 |

- **Automatic** means `-fix` applies it. The policy reserves this for plain text assigned to a typed `div`, which neither corpus contains.
- **Suggested** means `-fix -accept-suggestions` applies it. Nearly all replace a DOM sink with a [safevalues](https://github.com/google/safevalues) setter. That adds a dependency and may strip markup or block a URL, so someone has to decide.
- **Skipped** candidates have a suspicious shape but too little type information to report.

The review moved one Angular finding to manual guidance. Replacing `script.innerHTML` with `script.textContent` would trigger the script-content rule. The other suggestions were unchanged.

Applying the original 119 suggestions to copies of both corpora with safevalues 1.2.0 installed added no type errors under TypeScript 7.1.2. The unmodified copies already have many errors because their packages are not installed, so this check could miss some. Nobody has run either project's tests on the result.

## Is it the same work?

Yes for findings. The syntax scans reported parse errors in 21 VS Code files in Go and 22 in Rust, and in 71 Angular files in Go and 138 in Rust. Both typed runs processed every selected file. [compare.py](https://github.com/paullepoulpe/safety-web/blob/main/bench/compare.py) found no difference in any range, rule, confidence, message, fix or suggestion, in all four runs. It did find 68 files where only one engine reports a syntax error, 67 of them in Angular and mostly generated `GOLDEN_PARTIAL.js` fixtures. No findings differ in those files.

## Read with care

- This compares two toolchains, not two languages. Syntax runs compare the Go TypeScript parser with Oxc's. Typed runs compare TypeScript 7.1.2 with tsrs 7.1.0.
- The recorded Go runs used `GOGC=400`, which trades memory for time. The CLI now respects the Go runtime default. Set the environment variable explicitly to reproduce the original measurements.
- Neither corpus has `node_modules` installed. Types from packages are missing, so a real checkout loads more and may report differently.

## Reproduce the measurements

The benchmark includes a baseline query with the standalone tsqr command. Clone it beside safety-web for this comparison only.

```sh
git clone https://github.com/paullepoulpe/tsqr.git ../tsqr
git -C ../tsqr checkout e2e5b0e417c0
go build -o bin/safety-web ./cmd/safety-web
(cd ../tsqr && go build -o ../safety-web/bin/tsqr ./cmd/tsqr)
(cd rust && cargo build --locked --release)
(cd ../tsqr/rust && cargo build --locked --release --target-dir ../../safety-web/rust/target)
GOGC=400 python3 bench/run.py bin rust/target/release PATH/TO/vscode PATH/TO/angular --jobs 8
```

The Rust build needs the toolchain in [rust-toolchain.toml](https://github.com/paullepoulpe/safety-web/blob/main/rust/rust-toolchain.toml). Homebrew's `cargo` ignores that file, so put a rustup toolchain first on `PATH`. Raw numbers: [8 jobs](https://github.com/paullepoulpe/safety-web/blob/main/bench/results-jobs8.json), [1 job](https://github.com/paullepoulpe/safety-web/blob/main/bench/results-jobs1.json).
