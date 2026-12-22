// Complete only a bare host, with optional port and path. Leave other input
// for native validation, including explicit HTTP and unsupported schemes.
export function davAddress(input: string): string {
  const address = input.trim();
  const host = address.startsWith("//") ? address.slice(2) : address;
  if (/^https?:/i.test(host) || !/^(?:\[[\da-f:.]+\]|[^\s:/\\?#@]+)(?::\d+)?(?:\/.*)?$/i.test(host))
    return address;
  return `https://${host}`;
}
