// The player's progress: pure data and rules, no browser APIs (see components/useProgress.ts).
// Stored in localStorage and exported/imported as JSON, so the shape is versioned:
// bump VERSION and add a step to `migrate` whenever it changes.
import { isAvatarId, type AvatarId } from './sprites.ts';

export const VERSION = 1;

export type QuestRecord = { xp: number; coins: number; at: string };

export type Progress = {
  version: typeof VERSION;
  avatar: AvatarId | null;
  /** Finished lessons by locale-independent slug, e.g. "01-starter-village/03-hello-world". */
  quests: Record<string, QuestRecord>;
  badges: string[];
};

export function emptyProgress(): Progress {
  return { version: VERSION, avatar: null, quests: {}, badges: [] };
}

/** A lesson as the engine sees it: enough to reward it and place it on the map. */
export type Quest = { slug: string; zone: number; xp: number; boss: boolean };

export const coinsFor = (xp: number) => Math.round(xp / 10);

export function totals(p: Progress) {
  let xp = 0;
  let coins = 0;
  for (const q of Object.values(p.quests)) {
    xp += q.xp;
    coins += q.coins;
  }
  return { xp, coins, ...levelFor(xp) };
}

/** Level L starts at 50·L·(L−1) XP: 0, 100, 300, 600, 1000… each level asks 100 XP more than the last. */
export function levelFor(xp: number) {
  let level = 1;
  while (xp >= 50 * (level + 1) * level) level++;
  const floor = 50 * level * (level - 1);
  const next = 50 * (level + 1) * level;
  return { level, intoLevel: xp - floor, levelSize: next - floor };
}

export type Reward = { xp: number; coins: number; levelUp: number | null; badges: string[] };

/** Marks a quest done. Returns the new progress and what was earned (null if it was already done). */
export function completeQuest(p: Progress, quest: Quest, zoneId: string, now = new Date()): { progress: Progress; reward: Reward | null } {
  if (p.quests[quest.slug]) return { progress: p, reward: null };
  const coins = coinsFor(quest.xp);
  const before = totals(p).level;
  const badges = [];
  if (Object.keys(p.quests).length === 0) badges.push('first-quest');
  if (quest.boss) badges.push(`boss-${zoneId}`);
  const newBadges = badges.filter((b) => !p.badges.includes(b));
  const progress: Progress = {
    ...p,
    quests: { ...p.quests, [quest.slug]: { xp: quest.xp, coins, at: now.toISOString() } },
    badges: [...p.badges, ...newBadges],
  };
  const after = totals(progress).level;
  return { progress, reward: { xp: quest.xp, coins, levelUp: after > before ? after : null, badges: newBadges } };
}

export type ZoneState = 'done' | 'current' | 'fog' | 'soon';

/**
 * Soft locking: every zone can be visited, but the map recommends one.
 * The first unfinished zone (in order) is "current"; zones after it are "fog";
 * a zone is "done" once its boss — or, without a boss yet, every lesson — is finished.
 */
export function zoneStates(p: Progress, zones: { number: number; quests: Quest[] }[]): Map<number, ZoneState> {
  const states = new Map<number, ZoneState>();
  let current: number | null = null;
  for (const z of [...zones].sort((a, b) => a.number - b.number)) {
    if (z.quests.length === 0) {
      states.set(z.number, 'soon');
      continue;
    }
    const boss = z.quests.find((q) => q.boss);
    const done = boss ? Boolean(p.quests[boss.slug]) : z.quests.every((q) => p.quests[q.slug]);
    if (done) states.set(z.number, 'done');
    else if (current === null) {
      current = z.number;
      states.set(z.number, 'current');
    } else states.set(z.number, 'fog');
  }
  return states;
}

/** The next quest Ferris recommends inside a zone: the first unfinished one, in order. */
export function nextQuest<Q extends Quest>(p: Progress, quests: Q[]): Q | null {
  return quests.find((q) => !p.quests[q.slug]) ?? null;
}

// ---------- serialization (localStorage and export files are untrusted input) ----------

const isRecord = (v: unknown): v is Record<string, unknown> => typeof v === 'object' && v !== null && !Array.isArray(v);
const isCount = (v: unknown): v is number => Number.isInteger(v) && (v as number) >= 0 && (v as number) <= 1_000_000;
const SLUG = /^[a-z0-9-]+\/[a-z0-9-]+$/;
const BADGE = /^[a-z0-9-]+$/;

/** Upgrades older saves to the current shape. Version 1 is the first, so there is nothing to upgrade yet. */
function migrate(raw: Record<string, unknown>): Record<string, unknown> {
  return raw;
}

export class ProgressError extends Error {}

/** Parses and validates a save. Throws ProgressError on anything malformed, so a bad import changes nothing. */
export function parseProgress(text: string): Progress {
  let raw: unknown;
  try {
    raw = JSON.parse(text);
  } catch {
    throw new ProgressError('not JSON');
  }
  if (!isRecord(raw) || !Number.isInteger(raw.version)) throw new ProgressError('not a Ferris Quest save');
  if ((raw.version as number) > VERSION) throw new ProgressError(`save version ${raw.version} is newer than this site (${VERSION})`);
  const data = migrate(raw);

  const avatar = data.avatar === null || data.avatar === undefined ? null : data.avatar;
  if (avatar !== null && !isAvatarId(avatar)) throw new ProgressError('unknown avatar');

  if (!isRecord(data.quests)) throw new ProgressError('quests missing');
  const quests: Record<string, QuestRecord> = {};
  for (const [slug, q] of Object.entries(data.quests)) {
    if (!SLUG.test(slug) || !isRecord(q) || !isCount(q.xp) || !isCount(q.coins) || typeof q.at !== 'string' || Number.isNaN(Date.parse(q.at)))
      throw new ProgressError(`bad quest ${slug}`);
    quests[slug] = { xp: q.xp, coins: q.coins, at: q.at };
  }

  if (!Array.isArray(data.badges) || !data.badges.every((b) => typeof b === 'string' && BADGE.test(b))) throw new ProgressError('bad badges');

  return { version: VERSION, avatar, quests, badges: [...new Set(data.badges as string[])] };
}

export function serializeProgress(p: Progress): string {
  return JSON.stringify(p, null, 2);
}
