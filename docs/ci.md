# Run in CI

Install the application dependencies first. Choose the TypeScript config that covers the browser code you ship.

```sh
safety-web -project tsconfig.json -json -stats > findings.jsonl
```

Read the exit status even if the output file is empty. Keep stderr with the build logs.

| Exit | Meaning | Action |
| --- | --- | --- |
| 0 | No findings | Check coverage and skipped candidates. |
| 1 | Findings in the original files | Review the report. After applying changes, scan again. |
| 2 | Invalid options, setup failure or file errors | Treat the scan as incomplete. Inspect stderr and file errors. |

`-stats` writes totals and timings to stderr. `-jobs 4` limits concurrent file scans or checkers. The Rust compiler can still use other threads.

## Read a record

`-json` emits one object per file. For a file containing `document.write<string>(text)`, a typed run produces this record, formatted here for readability.

```json
{
  "file": "/tmp/example/page.ts",
  "findings": [{
    "start": 0, "end": 28,
    "rule": "html.write",
    "confidence": "typed",
    "help": "Build DOM nodes instead of writing into the document stream."
  }],
  "skipped": 0
}
```

Offsets count UTF-8 bytes from zero. The end is exclusive. Read `error` when present, even on files without findings. A single expression can contribute several skipped checks.

## Summarize findings by rule

```sh
jq -r '.findings[] | .rule' findings.jsonl | sort | uniq -c | sort -rn
```

Count a finding with two suggestions once. The JSON edits preview alternatives for the original source. Use the engine to apply changes so it can combine edits, check conflicts and resolve imports. [Review the selection rules](./fixes.md) before enabling writes.
