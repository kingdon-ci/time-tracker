// Issue #19: the rolling comp covers the five calendar months before the view
// month. Stale history must not let older months slide into the window, and
// the gap has to be named. Run with: cd web && npm test
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { rollingWindow, missingMonthsLabel } from '../src/lib/rollingComp.ts';

const month = (year: number, m: number, hours_diff: number) => ({ year, month: m, hours_diff });
const keys = (months: { year: number; month: number }[]) => months.map(m => `${m.year}-${m.month}`);

test('contiguous history gives the five months before the view month', () => {
  const history = [
    month(2026, 6, 100), // outside the window
    month(2026, 7, 1), month(2026, 8, 2), month(2026, 9, 3), month(2026, 10, 4), month(2026, 11, 5),
  ];
  const window = rollingWindow(history, 2026, 12);

  assert.deepEqual(keys(window.months), ['2026-7', '2026-8', '2026-9', '2026-10', '2026-11']);
  assert.deepEqual(window.missing, []);
});

test('stale history does not borrow older months', () => {
  // History stops at September, viewing December.
  const history = [
    month(2026, 5, 100), month(2026, 6, 100),
    month(2026, 7, 1), month(2026, 8, 2), month(2026, 9, 3),
  ];
  const window = rollingWindow(history, 2026, 12);

  assert.deepEqual(keys(window.months), ['2026-7', '2026-8', '2026-9']);
  assert.deepEqual(window.missing, ['2026-10', '2026-11']);
});

test('months before history began are not missing', () => {
  const window = rollingWindow([month(2024, 11, 1), month(2024, 12, 2)], 2025, 1);

  assert.deepEqual(keys(window.months), ['2024-11', '2024-12']);
  assert.deepEqual(window.missing, []);
});

test('empty history reports nothing missing', () => {
  assert.deepEqual(rollingWindow([], 2026, 12), { months: [], missing: [] });
});

test('the window and its gaps cross a year boundary', () => {
  // Viewing February 2027: the window is Sep 2026 - Jan 2027.
  const history = [month(2026, 8, 100), month(2026, 9, 1), month(2026, 10, 2), month(2026, 12, 4)];
  const window = rollingWindow(history, 2027, 2);

  assert.deepEqual(keys(window.months), ['2026-9', '2026-10', '2026-12']);
  assert.deepEqual(window.missing, ['2026-11', '2027-01']);
});

test('the view month itself is never part of the window', () => {
  const history = [month(2026, 9, 1), month(2026, 10, 2), month(2026, 11, -9)];
  const window = rollingWindow(history, 2026, 11);

  assert.deepEqual(keys(window.months), ['2026-9', '2026-10']);
});

test('missingMonthsLabel names the months', () => {
  assert.equal(missingMonthsLabel(['2026-10', '2026-11']), 'History missing: Oct 2026, Nov 2026');
});

test('missingMonthsLabel is null when nothing is missing', () => {
  assert.equal(missingMonthsLabel([]), null);
});

test('missingMonthsLabel shows an unreadable key as is', () => {
  assert.equal(missingMonthsLabel(['2026-10', 'not-a-month']), 'History missing: Oct 2026, not-a-month');
});
