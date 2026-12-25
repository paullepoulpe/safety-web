# Choose a fix

Run on a clean working tree. A scan without write flags leaves files untouched.

| Command | What gets written |
| --- | --- |
| `safety-web -project tsconfig.json` | Nothing |
| `safety-web -project tsconfig.json -fix` | Automatic fixes |
| `safety-web -project tsconfig.json -fix -accept-suggestions` | Automatic fixes and the sole or preferred suggestion for each eligible finding |

The last command writes **without prompting**. A preferred suggestion expresses the policy’s choice. If only one option survives, the command can apply that option even when it has no preferred marker. To choose a different alternative, edit that site by hand.

## Why did only one line change?

```diff
 const div = document.createElement("div");
-div.innerHTML = "Loading";
+div.textContent = "Loading";
 div.innerHTML = "A &amp; B";
```

The browser decodes `&amp;` in markup. Switching to text would expose the entity spelling. Automatic edits require a typed `HTMLDivElement`, plain `.innerHTML =` and a literal without `<`, `&`, carriage returns or null characters. Other eligible HTML elements can receive a text suggestion. Scripts and styles are excluded.

## When does safevalues appear?

For supported, typed operations the scanner can suggest imports from `safevalues/dom` and, for markup, `sanitizeHtml` from `safevalues`. Check that your project has the dependency. Review rendered output, URL handling and tests. The scanner never installs packages.

| Operation | Suggested helper |
| --- | --- |
| `innerHTML`, `outerHTML`, `srcdoc` | `setElementInnerHtml`, `setElementOuterHtml`, `setIframeSrcdoc` |
| `insertAdjacentHTML(position, html)`, `document.write(html)` | `elementInsertAdjacentHtml`, `documentWrite` |
| Anchor, area or location `href` | `setAnchorHref`, `setAreaHref`, `setLocationHref` |
| Form `action`, button or input `formAction` | `setFormAction`, `setButtonFormaction`, `setInputFormaction` |
| `location = url`, including window and document properties | `setLocationHref` |
| Location `assign` or `replace`, window `open` | `locationAssign`, `locationReplace`, `windowOpen` |

Detection covers more forms than these templates. For example, `document.write<string>(text)` is reported, but the template only accepts a plain call. The setter suggestions also avoid replacing an assignment whose result is used.

## Withheld or manual?

A **withheld** message explains why one edit could not be built, for example because adding an import would turn a script into a module. Another suggestion may still be available. **Manual** means no edit is available. Read the [rule guidance](./catalogue.md), inspect the input and decide whether the operation should remain.

Review `git diff`, run the application tests and scan again. Exit status reflects the files before edits.
