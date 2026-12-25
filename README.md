# safety-web

Review browser APIs that interpret strings as HTML, code, styles or URLs. safety-web scans JavaScript and TypeScript, points to each call or assignment, and separates automatic fixes from changes that need a decision.

```diff
 const div = document.createElement("div");
-div.innerHTML = "Loading";
+div.textContent = "Loading";
 div.innerHTML = html;
```

Both assignments deserve attention. The first is a plain string going into a known `div`. The second might be intended as text or as markup. safety-web fixes the first automatically and offers choices for the second.

[What it checks](#what-it-checks) · [Review fixes](#review-fixes) · [Benchmarks](bench/README.md) · [tsqr](https://github.com/paullepoulpe/tsqr)

## Build

Clone with submodules to get the exact version of tsqr used by both implementations. You need access to both repositories.

```sh
git clone --recurse-submodules git@github.com:paullepoulpe/safety-web.git
cd safety-web
```

Already cloned? Run `git submodule update --init` after checkout and whenever the pinned tsqr revision changes.

Choose one build. Both binaries accept the same options.

**Go 1.27**

```sh
go build -o bin/safety-web ./cmd/safety-web
```

**Rust 1.101** with rustup

```sh
(cd rust && cargo build --locked --release)
mkdir -p bin
cp rust/target/release/safety-web bin/safety-web
```

## Try it on one file

```sh
demo=$(mktemp -d)
cat > "$demo/page.ts" <<'TS'
export function render(html: string) {
  const div = document.createElement("div");
  div.innerHTML = "Loading";
  div.innerHTML = html;
  return div;
}
TS
bin/safety-web -typed "$demo/page.ts"
```

Expect two `html.innerHTML` findings on lines 3 and 4. The summary counts **findings**, so two possible edits for the same line count once.

```text
Findings: 2 (automatic: 1, suggested: 1, manual: 0)
```

Exit code **1** means the scan found something, even if it applied a fix. Apply the automatic change and inspect the file.

```sh
bin/safety-web -typed -fix "$demo/page.ts"
cat "$demo/page.ts"
```

The result should match the diff above. Rerun the scan to see the remaining decision.

## Scan a project

Run from your application directory with the binary on your `PATH`. Install the application’s dependencies first so the checker can resolve their types.

```sh
safety-web -project tsconfig.json
```

Use **`-project`** for a project’s compiler options and file list. For individual paths, use **`-typed src`** with browser defaults or **`src`** alone for a syntax scan. A syntax scan can distinguish a shadowed global from the browser name. It has less evidence for common names like `replace` or `open`.

A **typed** finding means the checker established the relevant type. A **possible** finding has weaker evidence. A **skipped** candidate lacked evidence required by the rule. Missing declarations and `any` can leave gaps. The scanner identifies operations to review. It does not trace attacker-controlled input or prove that a finding is exploitable.

## What it checks

| Area | Examples | Review question |
| --- | --- | --- |
| HTML and attributes | `innerHTML`, `srcdoc`, `insertAdjacentHTML`, sensitive `setAttribute` calls | Is the value text, or does it need an HTML parser? |
| Code execution | `eval`, `new Function`, string timers | Can a callback or a data parser replace dynamic code? |
| Scripts, styles and workers | Script URLs, stylesheet replacement, `Worker`, `importScripts` | Who controls the loaded resource or executable text? |
| Navigation | `location.assign`, `window.open`, form actions | Which destinations and URL schemes should be accepted? |
| Trust boundaries | Trusted Types policy creation, review-based conversions | Where is the value validated before it is trusted? |

See the [sample inputs](testdata/safety-web/input.ts) alongside the [typed findings](testdata/safety-web/typed.txt) and [syntax findings](testdata/safety-web/syntax.txt) for concrete cases. The rule lists live in [Go](rules.go) and [Rust](rust/src/lib.rs).

## Review fixes

- **Automatic** edits run with `-fix`. Currently this covers simple `innerHTML` writes of plain literal text to a typed `HTMLDivElement`.
- **Suggested** edits need a choice. For the demo, `textContent` displays markup literally. The [SafeValues](https://github.com/google/safevalues) alternative sanitizes the markup before passing it to a DOM setter. Sanitization can remove content and generated imports require the `safevalues` package.
- **Manual** findings include guidance without an applicable patch. A withheld edit includes a reason when available.

Inspect options with `-json` before opting into `-fix -accept-suggestions`. That combination applies automatic fixes and the sole or preferred suggestion for each eligible finding **without prompting**. It does not install dependencies. Use a clean working tree, review the diff, then type-check and test the application.

## CI and reporting

```sh
safety-web -project tsconfig.json -json -stats > findings.jsonl
```

Each stdout line is a JSON object for one file. Findings carry a rule name, confidence, help and UTF-8 byte offsets. Timing and counts go to stderr. Use `-jobs N` to adjust concurrency.

| Exit | Meaning |
| --- | --- |
| 0 | No findings. Check the skipped count for coverage. |
| 1 | Findings in the original input, including any fixed during the scan. |
| 2 | Invalid arguments, setup failure or a file error. Results may be incomplete. |

## Development

Both engines run the same policy fixtures. When changing a rule, add a positive example and a similar expression that should be ignored. Check the [resulting edits](testdata/safety-web/fixed.txt) as well as the findings.

```sh
go test ./...
(cd rust && cargo test --locked)
```
