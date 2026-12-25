# Code and workers

```ts
setTimeout(() => run(), 50);  // callback, ignored
setTimeout("run()", 50);      // code.setTimeout
new Worker(script);           // worker.Worker
```

Timers need a first argument. The scanner accepts inline functions, flags source text and skips an unresolved timer argument when it cannot tell which it is. Prefer a callback. For dynamic dispatch, map allowed names to functions.

`Function(body)` and `new Function(body)` share `code.Function`. Calls to `eval` and `importScripts` need arguments. The policy also looks for `bind`, `call` and `apply` on those two functions. It does not follow an arbitrary alias.

For workers, review where the URL comes from and which scope the registration requests. Check every URL passed to `importScripts`.

## code rules

| Rule | Operation | Receiver | Evidence |
| --- | --- | --- | --- |
| `code.eval` | Call | Browser global | Optional |
| `code.Function` | Call or new | Browser global | Optional |
| `code.setInterval` | Call | Browser global | Optional |
| `code.setTimeout` | Call | Browser global | Optional |

## worker rules

| Rule | Operation | Receiver | Evidence |
| --- | --- | --- | --- |
| `worker.Worker` | New | Browser global | Optional |
| `worker.SharedWorker` | New | Browser global | Optional |
| `worker.importScripts` | Call | Browser global | Optional |
| `worker.register` | Call | `ServiceWorkerContainer` | Required |
