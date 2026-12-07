// Entries dated after today (e.g. PTO put on the calendar ahead of time) are
// scheduled, not worked: they show as "Coming soon!" but count toward nothing
// until their day arrives. Dates are YYYY-MM-DD strings.
//
// Keep this module free of imports so `node --test` can load it directly.

export interface Dated {
  date?: string | null;
}

export function isScheduled(entry: Dated, todayStr: string): boolean {
  return !!entry.date && entry.date > todayStr;
}

export function countedEntries<T extends Dated>(entries: T[], todayStr: string): T[] {
  return entries.filter(e => !isScheduled(e, todayStr));
}

/** Weekdays from startStr through the earlier of endStr and todayStr, inclusive. */
export function weekdaysThrough(startStr: string, endStr: string, todayStr: string): number {
  const lastStr = endStr < todayStr ? endStr : todayStr;
  const [y, m, d] = startStr.split('-').map(Number);
  const cur = new Date(Date.UTC(y, m - 1, d));
  let count = 0;
  while (cur.toISOString().slice(0, 10) <= lastStr) {
    const day = cur.getUTCDay();
    if (day !== 0 && day !== 6) count++;
    cur.setUTCDate(cur.getUTCDate() + 1);
  }
  return count;
}

export function localDateString(date: Date): string {
  return `${date.getFullYear()}-${String(date.getMonth() + 1).padStart(2, '0')}-${String(date.getDate()).padStart(2, '0')}`;
}
