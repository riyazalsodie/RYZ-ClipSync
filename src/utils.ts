export function formatTimestamp(timestamp: number): string {
  const date = new Date(timestamp);
  const now = Date.now();
  const diff = now - timestamp;

  if (diff < 60_000) return "Now";

  if (diff < 3_600_000) {
    return `${Math.floor(diff / 60_000)}m`;
  }

  if (diff < 86_400_000) {
    return `${Math.floor(diff / 3_600_000)}h`;
  }

  const days = Math.floor(diff / 86_400_000);
  if (days === 1) return "1d";
  if (days < 7) return `${days}d`;

  return date.toLocaleDateString("en-US", { month: "short", day: "numeric" });
}

export function isHttpUrl(text?: string): boolean {
  return !!text && /^https?:\/\//i.test(text.trim());
}

export function imageSource(item: {
  imagePath?: string;
  thumbnail?: string;
  dataUrl?: string;
}): string {
  return item.imagePath || item.thumbnail || item.dataUrl || "";
}
