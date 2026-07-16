export function normalizeHostname(input: string): string {
  const candidate = input.trim().includes("://") ? input.trim() : `https://${input.trim()}`;
  const url = new URL(candidate);
  const hostname = url.hostname.toLowerCase().replace(/\.$/, "");
  if (!hostname.includes(".") || hostname === "localhost") throw new Error("Enter a valid public domain");
  return hostname;
}

export function formatRemaining(endsAt: string, now = Date.now()): string {
  const total = Math.max(0, new Date(endsAt).getTime() - now);
  const hours = Math.floor(total / 3_600_000);
  const minutes = Math.floor((total % 3_600_000) / 60_000);
  const seconds = Math.floor((total % 60_000) / 1_000);
  return hours > 0 ? `${hours}h ${minutes}m` : `${minutes}:${String(seconds).padStart(2, "0")}`;
}

export function localDateTime(iso: string): string {
  return new Intl.DateTimeFormat(undefined, { dateStyle: "medium", timeStyle: "short" }).format(new Date(iso));
}
