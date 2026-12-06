id: nemotron-3.5-lightning-free
strength: TypeScript generic type system design
node: missing
```
type groupBy<T, K extends PropertyKey>(items: T[], key: (item: T) => K): Record<K, T[]> {
  const groups: Record<K, T[]> = {} as Record<K, T[]>;
  for (const item of items) {
    const k = key(item);
    (groups[k] ||= []).push(item);
  }
  return groups;
}
```