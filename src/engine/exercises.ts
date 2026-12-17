// Exercise rules: checking answers and reading Playground test runs. Pure, no browser APIs.

/** Marks a gap in a fill-in-the-blank exercise. */
export const BLANK = '___';

type Common = { id: string; prompt: string; hints: string[] };

/** An exercise in one language, as the lesson page hands it to the browser. */
export type ExerciseView = Common &
  (
    | { kind: 'code'; starter: string; tests: string; goals: { test: string; text: string }[]; solution: string }
    | { kind: 'quiz'; options: string[]; answer: number; explain: string | null }
    | { kind: 'fill'; parts: string[]; answers: string[]; solution: string }
    | { kind: 'order'; lines: string[]; solution: string }
  );

const normalize = (s: string) => s.trim().replace(/\s+/g, ' ');

/** Which blanks are right. Surrounding and repeated whitespace does not matter. */
export function checkFill(answers: string[], given: string[]): boolean[] {
  return answers.map((a, i) => normalize(given[i] ?? '') === normalize(a));
}

/**
 * A fixed shuffle of 0..n-1 for a given seed, never the identity, so the server-rendered
 * and the hydrated page agree and the puzzle never starts solved.
 */
export function shuffledOrder(n: number, seed: string): number[] {
  let h = 2166136261;
  for (const c of seed) h = Math.imul(h ^ c.charCodeAt(0), 16777619);
  const rand = () => {
    h = Math.imul(h ^ (h >>> 15), 2246822507) ^ Math.imul(h ^ (h >>> 13), 3266489909);
    return ((h ^= h >>> 16) >>> 0) / 2 ** 32;
  };
  const order = Array.from({ length: n }, (_, i) => i);
  for (let i = n - 1; i > 0; i--) {
    const j = Math.floor(rand() * (i + 1));
    [order[i], order[j]] = [order[j], order[i]];
  }
  if (n > 1 && order.every((v, i) => v === i)) order.push(order.shift()!);
  return order;
}

// ---------- Rust Playground ----------

export const PLAYGROUND_URL = 'https://play.rust-lang.org/execute';

/** Same setup scripts/verify-content.ts uses: the code is a library run with `cargo test`. */
export function playgroundRequest(code: string) {
  return { channel: 'stable', mode: 'debug', edition: '2024', crateType: 'lib', tests: true, backtrace: false, code };
}

export type TestStatus = 'ok' | 'failed' | 'ignored';

export type TestRun =
  | { kind: 'compile-error'; log: string }
  | { kind: 'tests'; results: Record<string, TestStatus>; passed: boolean; log: string };

// Cargo's own progress lines say nothing useful to a learner.
const CARGO_NOISE = /^\s*(Compiling|Finished|Running|Blocking|Downloaded?|Updating) |^error: test failed, to rerun/;

/** Reads the Playground's answer to a `tests: true` run. */
export function parseTestRun(res: { success: boolean; stdout: string; stderr: string }): TestRun {
  const stderr = res.stderr
    .split('\n')
    .filter((l) => !CARGO_NOISE.test(l))
    .join('\n')
    .trim();
  if (!/^running \d+ tests?$/m.test(res.stdout)) return { kind: 'compile-error', log: stderr || res.stdout.trim() };
  const results: Record<string, TestStatus> = {};
  for (const m of res.stdout.matchAll(/^test (\S+) \.\.\. (ok|FAILED|ignored)/gm)) {
    results[m[1].split('::').at(-1)!] = m[2] === 'FAILED' ? 'failed' : (m[2] as TestStatus);
  }
  const statuses = Object.values(results);
  const passed = res.success && statuses.length > 0 && statuses.every((s) => s === 'ok');
  return { kind: 'tests', results, passed, log: [stderr, res.stdout.trim()].filter(Boolean).join('\n\n') };
}
