# Review browser API usage

safety-web finds JavaScript and TypeScript that asks a browser to parse markup, execute code or navigate to a URL. Start with a finding and trace the value back to its source.

```ts
const div = document.createElement("div");
div.innerHTML = "Loading";
div.innerHTML = message;
```

Both writes use the HTML parser. For the first, a typed scan can switch to `textContent` automatically. For the second, imagine `message` contains `<b>Hi</b>`. Should the reader see the tags or **Hi**?

<div class="choices">

[Run this example →](./scan.md) [Compare the two fixes](./rules.md)

</div>

## Already have a report?

| If you see… | Start here |
| --- | --- |
| `html.innerHTML` or another rule ID | [Find the matching operation](./catalogue.md) |
| `possible` or a large skipped count | [Understand the type evidence](./trust.md) |
| A preferred suggestion | [Check what accepting it would change](./fixes.md) |
| Exit code 1 or 2 | [Interpret a CI run](./ci.md) |

## How much will it fix?

In a [typed scan of VS Code](./bench.md), 94 of 361 findings had a suggested change. The other 267 needed manual review. None qualified for an automatic edit. A finding identifies an operation worth inspecting. It takes application context to decide whether that operation is exploitable.

[Use the policy in Go or Rust](./embed.md) to run it alongside your own rules.
