// Issue #15: entries dated after today (e.g. PTO entered ahead of time) are
// scheduled, not worked. Run with: cd web && npm test
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { isScheduled, countedEntries, weekdaysThrough, localDateString } from '../src/lib/scheduled.ts';

const TODAY = '2026-12-04'; // Friday

test('an entry dated after today is scheduled', () => {
  assert.equal(isScheduled({ date: '2026-12-21' }, TODAY), true);
});

test('entries dated today, in the past, or undated are not scheduled', () => {
  assert.equal(isScheduled({ date: TODAY }, TODAY), false);
  assert.equal(isScheduled({ date: '2026-11-30' }, TODAY), false);
  assert.equal(isScheduled({ date: '' }, TODAY), false);
  assert.equal(isScheduled({}, TODAY), false);
});

test('countedEntries drops scheduled PTO and keeps worked days', () => {
  const worked = ['2026-12-01', '2026-12-02', '2026-12-03', '2026-12-04'].map(date => ({ date, duration_hours: 8 }));
  const pto = ['2026-12-21', '2026-12-22', '2026-12-23', '2026-12-24'].map(date => ({ date, duration_hours: 8 }));

  const counted = countedEntries([...worked, ...pto], TODAY);

  assert.deepEqual(counted, worked);
  assert.equal(counted.reduce((sum, e) => sum + e.duration_hours, 0), 32);
});

test('weekdaysThrough stops the current month at today', () => {
  assert.equal(weekdaysThrough('2026-12-01', '2026-12-31', TODAY), 4); // Tue Dec 1 - Fri Dec 4
});

test('weekdaysThrough gives a future month no weekdays yet', () => {
  assert.equal(weekdaysThrough('2027-01-01', '2027-01-31', TODAY), 0);
});

test('weekdaysThrough counts all of a completed month', () => {
  assert.equal(weekdaysThrough('2026-11-01', '2026-11-30', TODAY), 21);
});

test('localDateString formats the local calendar date as YYYY-MM-DD', () => {
  assert.equal(localDateString(new Date(2026, 11, 4, 23, 30)), '2026-12-04');
  assert.equal(localDateString(new Date(2027, 0, 9, 0, 5)), '2027-01-09');
});
