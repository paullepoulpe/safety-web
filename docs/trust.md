# Evidence and trust

A rule asks two separate questions. Is this the browser operation we care about? Does the value already have the trusted type that operation expects?

## Identify the receiver

```ts
declare const a: CSSStyleSheet;
declare const b: string;
declare const c: any;
a.replace(css);
b.replace("red", "blue");
c.replace(css);
```

In a typed scan the first call yields `css.replace`. The second belongs to a string. The third could be a stylesheet or a location, so both checks can be skipped.

A **typed** finding has positive evidence for the operation. A **possible** finding needs confirmation. A union can supply partial evidence. With no useful type, distinctive names such as `innerHTML` can still be reported. Common names like `replace` require evidence. An unrelated type rules out a match.

The scanner also recognizes unshadowed browser names such as `document`, `window.location` and `navigator.serviceWorker`. Local declarations can invalidate this shortcut. [Project mode](./scan.md) helps with imported types and aliases.

## Check the payload

The checker can suppress these operations when the relevant input is fully assignable to the listed type. A trusted option or position argument does not establish trust in the payload.

| Type | Payload checked |
| --- | --- |
| `TrustedHTML` | Simple writes to `innerHTML`, `outerHTML` or `srcdoc`. First argument of `parseFromString`, `createContextualFragment`, `parseHTMLUnsafe` and the non-streaming `*HTMLUnsafe` insertion methods. |
| `TrustedHTML` | Second argument of `insertAdjacentHTML`, third of `execCommand`, every argument of `write` and `writeln`. |
| `TrustedScript` | First argument of `eval` or a timer, or the value assigned to script `text`. |
| `TrustedScriptURL` | A script element’s `src`, the first argument of `Worker`, `SharedWorker` or service worker `register`, or every argument of `importScripts`. |

Compound writes keep the finding. A trusted right-hand side says nothing about the previous value. Syntax scans cannot apply these exemptions.

## What still needs review?

Inspect the code that creates trusted values. A type annotation cannot establish that a policy validates its input. The scanner does not trace data flow across your application. Dynamic keys and indirect calls can escape these patterns, and a zero skipped count covers only checks the scanner attempted.
