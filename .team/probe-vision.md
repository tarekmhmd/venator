id: nemotron-3.5-super-vl-free
strength: general-purpose software engineering
node: missing
```ts
function groupBy<T, K extends PropertyKey>(items: T[], key: (item: T) => K): Record<K, T[]> {
  const out: Record<K, T[]> = {};
  for (const x of items) (out[key(x)] ??= []).push(x);
  return out;
}
```
