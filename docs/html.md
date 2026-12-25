# HTML and attributes

```ts
node.setAttribute("title", label);  // ignored
node.setAttribute("onclick", code); // attribute.setAttribute
node.setAttribute(key, value);      // inspect possible names
```

For `setAttributeNS` the name is the second argument. Literal names are checked case-insensitively. The policy covers names starting with `on` plus `src`, `srcdoc`, `href`, `xlink:href`, `action`, `formaction` and `data`. A dynamic attribute name needs review even when the element is known.

## Markup review

Prefer text for a label. If the application intends to display markup, inspect its origin, sanitization and insertion context. For `srcdoc`, also review the iframe sandbox. [Compare two edits](./rules.md).

`execCommand` requires a command. A literal command must be `insertHTML`, ignoring case. A dynamic command remains a candidate. `parseHTMLUnsafe` is checked on the global `Document` constructor.

## html rules

| Rule | Operation | Receiver | Evidence |
| --- | --- | --- | --- |
| `html.innerHTML` | Write | `Element`, `ShadowRoot` | Optional |
| `html.outerHTML` | Write | `Element` | Optional |
| `html.srcdoc` | Write | `HTMLIFrameElement` | Optional |
| `html.insertAdjacentHTML` | Call | `Element` | Optional |
| `html.write` | Call | `Document` | Required |
| `html.writeln` | Call | `Document` | Required |
| `html.parseFromString` | Call | `DOMParser` | Optional |
| `html.createContextualFragment` | Call | `Range` | Optional |
| `html.parseHTMLUnsafe` | Call | `Document` | Optional |
| `html.setHTMLUnsafe` | Call | `Element`, `ShadowRoot` | Optional |
| `html.appendHTMLUnsafe` | Call | `Element`, `ShadowRoot` | Optional |
| `html.prependHTMLUnsafe` | Call | `Element`, `ShadowRoot` | Optional |
| `html.streamHTMLUnsafe` | Call | `Element`, `ShadowRoot` | Optional |
| `html.streamAppendHTMLUnsafe` | Call | `Element`, `ShadowRoot` | Optional |
| `html.streamPrependHTMLUnsafe` | Call | `Element`, `ShadowRoot` | Optional |
| `html.beforeHTMLUnsafe` | Call | `Element`, `CharacterData` | Optional |
| `html.afterHTMLUnsafe` | Call | `Element`, `CharacterData` | Optional |
| `html.replaceWithHTMLUnsafe` | Call | `Element`, `CharacterData` | Optional |
| `html.streamBeforeHTMLUnsafe` | Call | `Element`, `CharacterData` | Optional |
| `html.streamAfterHTMLUnsafe` | Call | `Element`, `CharacterData` | Optional |
| `html.streamReplaceWithHTMLUnsafe` | Call | `Element`, `CharacterData` | Optional |
| `html.execCommand` | Call | `Document` | Optional |

## attribute rules

| Rule | Operation | Receiver | Evidence |
| --- | --- | --- | --- |
| `attribute.setAttribute` | Call | `Element` | Optional |
| `attribute.setAttributeNS` | Call | `Element` | Optional |
