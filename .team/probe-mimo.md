id: opencode/mimo-v2.6-flash-free
strength: Generic TypeScript type-safe data utilities
node: missing
```ts
function groupBy<T, K extends PropertyKey>(items: T[], key: (item: T) => K): Record<K, T[]> {
  return items.reduce((acc, item) => {
    (acc[key(item)] ??= []).push(item);
    return acc;
  }, {} as Record<K, T[]>);
}
```
