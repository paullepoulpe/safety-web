# Review a finding

Start with the operation and the value it receives. The rule name identifies what the browser will do with that value. Confidence describes the evidence for the match. Neither tells you whether the value came from a trusted source.

## Text or markup?

Consider `div.innerHTML = message` from the [first scan](./scan.md). Trace `message` back to the caller. What should a user see if it contains `<b>Hi</b>`?

**If the message is text**, the browser should display the angle brackets. The first suggestion changes the property.

```ts
div.textContent = message;
```

**If the message is markup**, the second suggestion sanitizes it before the DOM write.

```ts
import { setElementInnerHtml } from "safevalues/dom";
import { sanitizeHtml } from "safevalues";

setElementInnerHtml(div, sanitizeHtml(message));
```

This is the preferred suggestion when both are available. Check that the project includes [safevalues](https://github.com/google/safevalues) and test representative content. Sanitization can remove elements or attributes the application relies on. The command adds imports but does not install packages.

Automatic edits cover a narrower case. The receiver must be a typed `HTMLDivElement`, the write must be a simple `.innerHTML =` assignment, and the value must be a literal without `<`, `&`, carriage returns or null characters. For example, `"A &amp; B"` needs review because the HTML parser decodes the entity and `textContent` would display it verbatim.

## Confidence and coverage

```ts
declare const sheet: CSSStyleSheet;
declare const name: string;
declare const target: any;

sheet.replace(css);
name.replace("a", "b");
target.replace(value);
```

A typed scan can identify the stylesheet call and rule out the string call. The last call has a common name and no reliable receiver type. It contributes to the skipped count.

| Label | How to read it |
| --- | --- |
| `typed` | The checker established the relevant type. Inspect the value and its source. |
| `possible` | The operation is distinctive enough to report with weaker evidence. Confirm the receiver first. |
| Skipped | The rule required evidence that was unavailable. Check dependencies, configuration and uses of `any`. |
| Withheld | The rule found an operation but could not render the requested edit. Read the reason alongside the finding. |

An unresolved receiver can affect more than one rule. The skipped count measures checks, not unique vulnerabilities.

Read [how the checker handles trust](./trust.md), [compare edits](./fixes.md) or [look up a rule](./catalogue.md).

## Check a rule against the fixtures

Run these commands from the repository root. Each reports the same source file with a different amount of type information.

```sh
safety-web testdata/safety-web/input.ts
safety-web -typed testdata/safety-web/input.ts
```

Read the [input](https://github.com/paullepoulpe/safety-web/blob/main/testdata/safety-web/input.ts) beside the [syntax results](https://github.com/paullepoulpe/safety-web/blob/main/testdata/safety-web/syntax.txt) and [typed results](https://github.com/paullepoulpe/safety-web/blob/main/testdata/safety-web/typed.txt). Each fixture entry starts with the source line. An asterisk marks a preferred suggestion. The [edited file](https://github.com/paullepoulpe/safety-web/blob/main/testdata/safety-web/fixed.txt) shows what accepting suggestions would write.
