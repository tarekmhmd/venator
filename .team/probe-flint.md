id: flint-40b-free
strength: TypeScript type system design
node: missing

```ts
function groupBy<T, K extends PropertyKey>(items: T[], key: (item: T) => K): Record<K, T[]> {
  const map = new Map<K, T[]>();
  for (const item of items) {
    const k = key(item);
    const arr = map.get(k);
    if (arr) arr.push(item);
    else map.set(k, [item]);
  }
  return Object.fromEntries(map) as Record<K, T[]>;
}
```
