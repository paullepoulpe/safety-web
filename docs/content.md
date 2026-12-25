# Resources, content and CSS

```ts
const script = document.createElement("script");
script.src = url;          // resource.src
script.textContent = code; // content.textContent
```

The same property means different things on different elements. A typed image `src` falls outside this rule. A script’s `src` selects code. Inspect the origin and construction of the URL.

For script and style nodes, switching to `textContent` can still feed the interpreter. Review the text itself and the code that constructs child nodes. The content rules cover HTML and SVG script and style elements where indicated.

For stylesheet replacement, check how selectors and declarations are built. The checker distinguishes `CSSStyleSheet.replace` from string and location methods.

## resource rules

| Rule | Operation | Receiver | Evidence |
| --- | --- | --- | --- |
| `resource.src` | Write | `HTMLScriptElement`, `HTMLIFrameElement`, `HTMLEmbedElement` | Required |
| `resource.data` | Write | `HTMLObjectElement` | Required |

## content rules

| Rule | Operation | Receiver | Evidence |
| --- | --- | --- | --- |
| `content.text` | Write | `HTMLScriptElement` | Required |
| `content.textContent` | Write | `HTMLScriptElement`, `SVGScriptElement`, `HTMLStyleElement`, `SVGStyleElement` | Required |
| `content.innerText` | Write | `HTMLScriptElement`, `SVGScriptElement`, `HTMLStyleElement`, `SVGStyleElement` | Required |
| `content.appendChild` | Call | `HTMLScriptElement`, `SVGScriptElement`, `HTMLStyleElement`, `SVGStyleElement` | Required |
| `content.append` | Call | `HTMLScriptElement`, `SVGScriptElement`, `HTMLStyleElement`, `SVGStyleElement` | Required |
| `content.prepend` | Call | `HTMLScriptElement`, `SVGScriptElement`, `HTMLStyleElement`, `SVGStyleElement` | Required |
| `content.replaceChildren` | Call | `HTMLScriptElement`, `SVGScriptElement`, `HTMLStyleElement`, `SVGStyleElement` | Required |
| `content.insertBefore` | Call | `HTMLScriptElement`, `SVGScriptElement`, `HTMLStyleElement`, `SVGStyleElement` | Required |
| `content.replaceChild` | Call | `HTMLScriptElement`, `SVGScriptElement`, `HTMLStyleElement`, `SVGStyleElement` | Required |

## css rules

| Rule | Operation | Receiver | Evidence |
| --- | --- | --- | --- |
| `css.replaceSync` | Call | `CSSStyleSheet` | Optional |
| `css.replace` | Call | `CSSStyleSheet` | Required |
