# Rule catalogue

Search for the exact ID from a report, such as `html.write`. Each reference lists the operation, receiver and whether it needs positive evidence. A rule can report a site even when there is no safe replacement.

| Guide | Groups | Review question |
| --- | --- | --- |
| [HTML and attributes](./html.md) | `html`, `attribute` | Which parser receives the input? |
| [Code and workers](./code.md) | `code`, `worker` | Who chooses the program or script URL? |
| [Resources, content and CSS](./content.md) | `resource`, `content`, `css` | What will interpret the inserted text or resource? |
| [Navigation and trust](./navigation.md) | `navigation`, `policy`, `conversion` | Who authorizes the destination or creates a trusted value? |

## Which spellings match?

```ts
el.innerHTML = value;             // html.innerHTML
el["innerHTML"] += value;         // html.innerHTML
document?.write?.(value);         // html.write
document.write<string>(value);    // html.write
el[key] = value;                  // no literal property name
```

Writes cover simple and compound assignments. Calls can use optional access, optional invocation or both. Literal bracket names have their own patterns. Generic calls and constructors opt in to [tsqr’s type argument option](https://paullepoulpe.github.io/tsqr/patterns.html). Each form still goes through [receiver and payload checks](./trust.md).

The replacement patterns deliberately cover fewer forms. For example, turning `+=` into a setter call would discard the old content. [See which fixes are available](./fixes.md).

## How to read the tables

**Required** means the receiver needs at least partial evidence, which can come from a known browser name. **Optional** means the scanner may report a possible match with an unknown type. Unrelated receivers, shadowed globals and argument checks still matter.
