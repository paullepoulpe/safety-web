# Embed the policy

Build a safety-web engine once, add any project rules, then scan each file. This lets a tool collect browser findings alongside its own diagnostics in one traversal.

## Go

From the safety-web checkout, run `go run ./examples/scan`.

<<< @/../examples/scan/main.go

In a separate module, copy the adapter replacement from [go.mod](https://github.com/paullepoulpe/safety-web/blob/main/go.mod) before running `go get github.com/paullepoulpe/safety-web@main`. Keep the adapter aligned with the tsqr revision.

## Rust

Inside `rust/`, run `cargo run --locked --example scan`.

<<< @/../rust/examples/scan.rs

In another crate, use the safety-web Git dependency and the same tsqr revision as [Cargo.toml](https://github.com/paullepoulpe/safety-web/blob/main/rust/Cargo.toml).

## Add a rule

Both programs print `Build DOM nodes instead of writing into the document stream.` They use syntax only. Register [your own rules](https://paullepoulpe.github.io/tsqr/rules.html) on the returned engine before scanning. In Rust, make the engine mutable for registration. For receiver checks, follow the [typed project guide](https://paullepoulpe.github.io/tsqr/projects.html).
