// What the address keeps, so that a link opens the same screen.

export const linked = new URLSearchParams(location.search);

export function queryString(
  values: Record<string, string | undefined>,
): string {
  const query = new URLSearchParams();
  for (const [name, value] of Object.entries(values)) {
    if (value !== undefined) query.set(name, value);
  }
  return `?${query.toString().replaceAll("%2C", ",")}`;
}
