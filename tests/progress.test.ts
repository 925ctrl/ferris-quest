import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  completeQuest, emptyProgress, exercisesSolved, levelFor, nextQuest, parseProgress, ProgressError, serializeProgress, solveExercise, totals, zoneStates, type Quest,
} from '../src/engine/progress.ts';

const q = (slug: string, zone: number, boss = false, xp = 50): Quest => ({ slug, zone, xp, boss });
const z1 = [q('01-a/01-x', 1), q('01-a/02-y', 1), q('01-a/03-boss', 1, true)];
const z2 = [q('02-b/01-x', 2)];

test('levels grow by 100 XP more each time', () => {
  assert.deepEqual([0, 99, 100, 299, 300, 600].map((xp) => levelFor(xp).level), [1, 1, 2, 2, 3, 4]);
  assert.deepEqual(levelFor(150), { level: 2, intoLevel: 50, levelSize: 200 });
});

test('completing a quest pays XP and coins once', () => {
  const first = completeQuest(emptyProgress(), z1[0], 'a', new Date('2026-01-01'));
  assert.deepEqual(first.reward, { xp: 50, coins: 5, levelUp: null, badges: ['first-quest'] });
  const again = completeQuest(first.progress, z1[0], 'a');
  assert.equal(again.reward, null);
  assert.equal(again.progress, first.progress);
  assert.deepEqual(totals(first.progress), { xp: 50, coins: 5, level: 1, intoLevel: 50, levelSize: 100 });
});

test('level up and boss badge are reported', () => {
  let p = completeQuest(emptyProgress(), z1[0], 'a').progress;
  const r = completeQuest(p, z1[2], 'a');
  assert.deepEqual(r.reward, { xp: 50, coins: 5, levelUp: 2, badges: ['boss-a'] });
  p = r.progress;
  assert.deepEqual(p.badges, ['first-quest', 'boss-a']);
});

test('soft locking: first unfinished zone is current, later ones fog, empty ones soon', () => {
  const zones = [{ number: 1, quests: z1 }, { number: 2, quests: z2 }, { number: 3, quests: [] }];
  assert.deepEqual([...zoneStates(emptyProgress(), zones)], [[1, 'current'], [2, 'fog'], [3, 'soon']]);
  // A zone with a boss is done when the boss is beaten, even with lessons skipped.
  const p = completeQuest(emptyProgress(), z1[2], 'a').progress;
  assert.deepEqual([...zoneStates(p, zones)], [[1, 'done'], [2, 'current'], [3, 'soon']]);
  // Visiting a later zone first does not move the recommendation.
  const ahead = completeQuest(emptyProgress(), z2[0], 'b').progress;
  assert.deepEqual([...zoneStates(ahead, zones)], [[1, 'current'], [2, 'done'], [3, 'soon']]);
});

test('next quest is the first unfinished one', () => {
  const p = completeQuest(emptyProgress(), z1[0], 'a').progress;
  assert.equal(nextQuest(p, z1), z1[1]);
  assert.equal(nextQuest(emptyProgress(), []), null);
});

test('saves round-trip through JSON', () => {
  let p = completeQuest(emptyProgress(), z1[0], 'a').progress;
  p = { ...p, avatar: 'ember' };
  assert.deepEqual(parseProgress(serializeProgress(p)), p);
});

test('malformed or hostile saves are rejected', () => {
  const ok = JSON.parse(serializeProgress(emptyProgress()));
  const bad = [
    'nope',
    '[]',
    JSON.stringify({ ...ok, version: 99 }),
    JSON.stringify({ ...ok, avatar: 'hacker' }),
    JSON.stringify({ ...ok, quests: { '../x': { xp: 1, coins: 0, at: '2026-01-01' } } }),
    JSON.stringify({ ...ok, quests: { '01-a/01-x': { xp: 1e9, coins: 0, at: '2026-01-01' } } }),
    JSON.stringify({ ...ok, quests: { '01-a/01-x': { xp: 1, coins: 0, at: 'yesterday' } } }),
    JSON.stringify({ ...ok, badges: ['<script>'] }),
  ];
  for (const text of bad) assert.throws(() => parseProgress(text), ProgressError, text);
});

test('version 1 saves gain an empty list of solved exercises', () => {
  const v1 = { version: 1, avatar: 'moss', quests: { '01-a/01-x': { xp: 50, coins: 5, at: '2026-01-01T00:00:00.000Z' } }, badges: ['first-quest'] };
  const p = parseProgress(JSON.stringify(v1));
  assert.equal(p.version, 2);
  assert.deepEqual(p.exercises, []);
  assert.deepEqual(p.quests, v1.quests);
});

test('solving exercises is idempotent and counted per lesson', () => {
  let p = solveExercise(emptyProgress(), 'a');
  assert.equal(solveExercise(p, 'a'), p);
  p = solveExercise(p, 'b');
  assert.equal(exercisesSolved(p, ['a', 'b', 'c']), 2);
  assert.deepEqual(parseProgress(serializeProgress(p)).exercises, ['a', 'b']);
  assert.throws(() => parseProgress(JSON.stringify({ ...p, exercises: ['../x'] })), ProgressError);
});
