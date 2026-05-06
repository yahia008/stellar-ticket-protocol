// Anti-bot engine: rate limiting + wallet blacklist
const RATE_WINDOW_MS = 60_000;
const MAX_REQUESTS_PER_WINDOW = 10;

interface RateEntry {
  count: number;
  windowStart: number;
}

const rateMap = new Map<string, RateEntry>();
const blacklist = new Set<string>();

export function isBlacklisted(address: string): boolean {
  return blacklist.has(address);
}

export function blacklistAddress(address: string): void {
  blacklist.add(address);
}

export function checkRateLimit(address: string): { allowed: boolean; reason?: string } {
  if (isBlacklisted(address)) {
    return { allowed: false, reason: "address blacklisted" };
  }

  const now = Date.now();
  const entry = rateMap.get(address);

  if (!entry || now - entry.windowStart > RATE_WINDOW_MS) {
    rateMap.set(address, { count: 1, windowStart: now });
    return { allowed: true };
  }

  entry.count += 1;
  if (entry.count > MAX_REQUESTS_PER_WINDOW) {
    // Auto-blacklist after sustained abuse
    if (entry.count > MAX_REQUESTS_PER_WINDOW * 3) {
      blacklistAddress(address);
    }
    return { allowed: false, reason: "rate limit exceeded" };
  }

  return { allowed: true };
}

export function getRateLimitStats(address: string) {
  return rateMap.get(address) ?? null;
}
