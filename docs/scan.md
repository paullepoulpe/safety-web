# Install and scan

Use the toolchain you already have. Install one binary. Both provide the `safety-web` command and share the same [policy tests](https://github.com/paullepoulpe/safety-web/tree/main/testdata/safety-web).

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

## Choose the files

From the root of your application, install its dependencies and point safety-web at the TypeScript project that builds your browser code.

```sh
safety-web -project tsconfig.json
```

For a single file, `safety-web -typed page.ts` uses browser defaults. For a quick syntax scan, run `safety-web src`. Syntax alone can recognize an unshadowed `eval`, but often cannot tell whether `replace` belongs to a string, a stylesheet or a browser location.

## Reproduce a finding

This example runs without a project. The export makes the file a module, so suggestions can add imports.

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
page.ts:3:3 html.innerHTML (typed) Use textContent for plain text, or sanitize intended markup with safevalues.
  automatic fix
page.ts:4:3 html.innerHTML (typed) Use textContent for plain text, or sanitize intended markup with safevalues.
  suggestion: set textContent, which shows markup literally
  preferred suggestion: use safevalues setElementInnerHtml with sanitized markup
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

The remaining line has two suggestions. [Compare the resulting code](./rules.md) before accepting either one. Use `-fix -accept-suggestions` only after reviewing the options. It writes the sole or preferred suggestion for **every eligible finding without prompting**. Some edits add safevalues imports.

[Choose a fix](./fixes.md) or [run the scan in CI](./ci.md).
