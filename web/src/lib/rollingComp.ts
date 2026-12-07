// The rolling comp balance covers the five calendar months before the view
// month, plus the live month. The window is picked by calendar, not by
// position: when history is stale, older months must not slide in to make up
// the numbers. The gap is reported instead, so the dashboard can say so.
// Mirrors brain/src/moving_average.rs so the web and the apps agree.
//
// Keep this module free of imports so `node --test` can load it directly.

export interface MonthRecord {
  year: number;
  /** 1-12 */
  month: number;
}

export interface RollingWindow<T> {
  /** History months inside the window, oldest first. */
  months: T[];
  /** "YYYY-MM" window months that history should cover but has no record for. */
  missing: string[];
}

const MONTH_NAMES = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];

function ordinal(year: number, month: number): number {
  return year * 12 + (month - 1);
}

export function rollingWindow<T extends MonthRecord>(
  history: T[],
  viewYear: number,
  viewMonth: number,
  size = 5,
): RollingWindow<T> {
  const view = ordinal(viewYear, viewMonth);
  const first = history.length > 0 ? Math.min(...history.map(m => ordinal(m.year, m.month))) : null;

  const months: T[] = [];
  const missing: string[] = [];
  for (let o = view - size; o < view; o++) {
    const found = history.find(m => ordinal(m.year, m.month) === o);
    if (found) {
      months.push(found);
    } else if (first !== null && o > first) {
      // Months before history began were never expected, so they are not missing.
      missing.push(`${Math.floor(o / 12)}-${String((o % 12) + 1).padStart(2, '0')}`);
    }
  }
  return { months, missing };
}

/** Warning text for the Rolling Comp gauge, or null when the history is complete. */
export function missingMonthsLabel(missing: string[]): string | null {
  if (missing.length === 0) return null;
  const names = missing.map(key => {
    const match = /^(\d{4})-(\d{2})$/.exec(key);
    const name = match ? MONTH_NAMES[Number(match[2]) - 1] : undefined;
    return match && name ? `${name} ${match[1]}` : key;
  });
  return `History missing: ${names.join(', ')}`;
}
