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

## Install

Choose either implementation. Both provide the `safety-web` command and share the same [policy tests](testdata/safety-web).

**Go 1.27**

```sh
git clone https://github.com/paullepoulpe/safety-web.git
cd safety-web
go install ./cmd/safety-web
```

**Rust 1.101**

```sh
cargo install --locked --git https://github.com/paullepoulpe/safety-web.git safety-web
```

## Run your first scan

From the root of your application, install its dependencies and point safety-web at the TypeScript project that builds your browser code.

```sh
safety-web -project tsconfig.json
```

For a single file, `safety-web -typed page.ts` uses browser defaults. For a quick syntax scan, run `safety-web src`. Syntax alone can recognize an unshadowed `eval`, but often cannot tell whether `replace` belongs to a string, a stylesheet or a browser location.

To reproduce the example without a project, try this in a shell.

```sh
demo=$(mktemp -d)
cat > "$demo/page.ts" <<'TS'
export function render(message: string) {
  const div = document.createElement("div");
  div.innerHTML = "Loading";
  div.innerHTML = message;
  return div;
}
TS
safety-web -typed "$demo/page.ts"
```

```text
Findings: 2 (automatic: 1, suggested: 1, manual: 0)
```

Exit code **1** means findings. The counts are per finding, so a line with two suggested edits counts once.

## Decide what to change

| Result | What happens with `-fix` | What to review |
| --- | --- | --- |
| Automatic | Writes the edit | Inspect the diff and run the tests. |
| Suggested | Leaves the code alone | Choose an alternative that preserves the intended behavior. |
| Manual | Leaves the code alone | Follow the guidance at the reported location. |

```sh
safety-web -typed -fix "$demo/page.ts"
cat "$demo/page.ts"
```

The remaining line has two suggestions. [Compare the resulting code](docs/rules.md) before accepting either one. Use `-fix -accept-suggestions` only after reviewing the options. It writes the sole or preferred suggestion for **every eligible finding without prompting**. Some edits add SafeValues imports.

## Run in CI

```sh
safety-web -project tsconfig.json -json -stats > findings.jsonl
```

Each line of stdout describes one file. The range of a finding uses zero-based UTF-8 byte offsets and excludes the end position. Totals and timings go to stderr. Limit concurrent file scans or checkers with `-jobs N`.

- **0** means no findings. Check the skipped count for gaps in type information.
- **1** means findings in the original input. Rerun after writing edits.
- **2** means a setup or file error. Results may be incomplete.

safety-web identifies review sites. A finding alone does not establish that an attacker controls the value. A clean scan does not establish that the application is secure.

## Development

The [Go](rules.go) and [Rust](rust/src/lib.rs) policies use [tsqr](https://paullepoulpe.github.io/tsqr/) for matching, type checks and edits. Both package managers fetch it during the build.

```sh
go test ./...
(cd rust && cargo test --locked)
```
