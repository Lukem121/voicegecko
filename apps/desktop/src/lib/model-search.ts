const normalize = (value: string) =>
  value.toLowerCase().replace(/[^a-z0-9]+/g, ' ').trim();

export function matchesModelSearch(query: string, ...labels: string[]) {
  const label = normalize(labels.join(' '));
  return normalize(query).split(' ').every((word) => label.includes(word));
}
