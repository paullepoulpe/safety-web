# Navigation and trust

```ts
window.open("");        // ignored
location.replace(next); // navigation.replace
location = next;        // navigation.location
```

Check the scheme and origin after URL resolution. Review opener behavior and form targets. `open` ignores calls without arguments and literal empty URLs. The location write also covers the bare browser global.

## Policy creation and conversions

For `createPolicy` with arguments, read the callbacks that create trusted values. Inspect each review-based conversion and the validation immediately before it. The conversion checks match method or function names regardless of import source, so verify the actual library before acting.

## navigation rules

| Rule | Operation | Receiver | Evidence |
| --- | --- | --- | --- |
| `navigation.navigate` | Call | `Navigation` | Required |
| `navigation.assign` | Call | `Location` | Required |
| `navigation.replace` | Call | `Location` | Required |
| `navigation.open` | Call | `Window` | Required |
| `navigation.href` | Write | `Location`, `HTMLAnchorElement`, `HTMLAreaElement`, `HTMLBaseElement` | Required |
| `navigation.action` | Write | `HTMLFormElement` | Required |
| `navigation.formAction` | Write | `HTMLButtonElement`, `HTMLInputElement` | Optional |
| `navigation.location` | Write | `Window`, `Document` | Required |

## policy rules

| Rule | Operation | Receiver | Evidence |
| --- | --- | --- | --- |
| `policy.createPolicy` | Call | `TrustedTypePolicyFactory` | Optional |

## conversion rules

| Rule | Operation | Receiver | Evidence |
| --- | --- | --- | --- |
| `conversion.htmlSafeByReview` | Call | Any | Optional |
| `conversion.scriptSafeByReview` | Call | Any | Optional |
| `conversion.resourceUrlSafeByReview` | Call | Any | Optional |
| `conversion.styleSheetSafeByReview` | Call | Any | Optional |
| `conversion.trustedResourceUrlSafeByReview` | Call | Any | Optional |
