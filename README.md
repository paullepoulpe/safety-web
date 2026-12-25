# safety-web

Find JavaScript and TypeScript that hands strings to browser APIs as markup, executable code or URLs. See which calls deserve review, why they were flagged, and which ones you can change automatically.

[Documentation](https://paullepoulpe.github.io/safety-web/) · [Rule guide](docs/rules.md) · [Benchmarks](bench/README.md)

## Two writes, one automatic fix

```diff
 const div = document.createElement("div");
-div.innerHTML = "Loading";
+div.textContent = "Loading";
 div.innerHTML = message;
```

The first assignment gives the HTML parser plain text. For a known `div`, safety-web can replace it with `textContent`. The second assignment needs a product decision. Should `"<b>Hi</b>"` appear literally, or should the reader see **Hi**?

safety-web reports both lines. Running `-fix` leaves the second one for you.

## Scan a project

With Rust 1.101, install the binary and run it from your application directory.

```sh
cargo install --locked --git https://github.com/paullepoulpe/safety-web.git safety-web
safety-web -project tsconfig.json
```

Prefer Go? [Install with Go 1.27](https://paullepoulpe.github.io/safety-web/scan.html). Both binaries run the same policy. Exit 1 means findings. Exit 2 means a scan error.

A finding points to a browser operation. Trace the input to decide whether anyone can abuse it. Check skipped candidates and file errors before drawing conclusions from a quiet scan.

- [Review a finding](https://paullepoulpe.github.io/safety-web/rules.html) and [compare fixes](https://paullepoulpe.github.io/safety-web/fixes.html).
- [Find a rule by ID](https://paullepoulpe.github.io/safety-web/catalogue.html) or [use JSON in CI](https://paullepoulpe.github.io/safety-web/ci.html).
- [Embed safety-web](https://paullepoulpe.github.io/safety-web/embed.html) in a Go or Rust analyzer.

## Development

The [Go](rules.go) and [Rust](rust/src/lib.rs) policies use [tsqr](https://paullepoulpe.github.io/tsqr/) for matching, type checks and edits. Both package managers fetch it during the build.

```sh
go test ./...
(cd rust && cargo test --locked)
```
