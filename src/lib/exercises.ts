// Exercises live in content/exercises/<id>/: an exercise.yaml plus, for code exercises,
// starter.rs, solution.rs and tests.rs. Every text a learner reads is given in both
// languages in the same file, so ES/EN parity holds by construction.
// Shared by the site build and scripts/verify-content.ts: keep it free of Astro-only imports.
import { readFile } from 'node:fs/promises';
import { join } from 'node:path';
import { z } from 'astro/zod';
import { parse as parseYaml } from 'yaml';
import type { Locale } from '../i18n/ui.ts';
import { BLANK, type ExerciseView } from '../engine/exercises.ts';

export const EXERCISES_DIR = 'content/exercises';

const localized = z.object({ es: z.string().min(1), en: z.string().min(1) });
const base = { prompt: localized, hints: z.array(localized).default([]) };

export const exerciseSchema = z.discriminatedUnion('kind', [
  /** Real Rust, run in the Playground against tests.rs. `goals` describes each #[test] for the learner. */
  z.object({ kind: z.literal('code'), ...base, goals: z.record(z.string(), localized) }),
  z
    .object({ kind: z.literal('quiz'), ...base, options: z.array(localized).min(2), answer: z.number().int().min(0), explain: localized.optional() })
    .refine((q) => q.answer < q.options.length, 'answer must be the index of one of the options'),
  /** Rust code with ___ blanks; filled with `answers` it must compile and run. */
  z
    .object({ kind: z.literal('fill'), ...base, code: z.string(), answers: z.array(z.string().min(1)).min(1) })
    .refine((f) => f.code.split(BLANK).length - 1 === f.answers.length, `one answer per ${BLANK} blank`),
  /** Lines of Rust in the right order; joined they must compile and run. Shown shuffled. */
  z.object({ kind: z.literal('order'), ...base, lines: z.array(z.string()).min(3) }),
]);

export type Exercise = z.infer<typeof exerciseSchema>;
export type CodeFiles = { starter: string; solution: string; tests: string };
export type LoadedExercise = { id: string; data: Exercise; files: CodeFiles | null };

/** Reads and validates one exercise. Throws with a readable message on anything malformed. */
export async function readExercise(root: string, id: string): Promise<LoadedExercise> {
  const dir = join(root, EXERCISES_DIR, id);
  let raw: unknown;
  try {
    raw = parseYaml(await readFile(join(dir, 'exercise.yaml'), 'utf8'));
  } catch (e) {
    throw new Error(`exercise ${id}: exercise.yaml is not valid YAML\n${(e as Error).message}`);
  }
  const parsed = exerciseSchema.safeParse(raw);
  if (!parsed.success) throw new Error(`exercise ${id}: exercise.yaml is invalid\n${z.prettifyError(parsed.error)}`);
  const data = parsed.data;
  if (data.kind !== 'code') return { id, data, files: null };
  const read = (f: string) => readFile(join(dir, f), 'utf8');
  return { id, data, files: { starter: await read('starter.rs'), solution: await read('solution.rs'), tests: await read('tests.rs') } };
}

/** Names of the #[test] functions, in source order. */
export function testNames(tests: string): string[] {
  return [...tests.matchAll(/#\[test\]\s*(?:#\[[^\]]*\]\s*)*fn\s+(\w+)/g)].map((m) => m[1]);
}

export const filledCode = (code: string, answers: string[]) => answers.reduce((src, a) => src.replace(BLANK, a), code);

export const orderedCode = (lines: string[]) => lines.join('\n');

/** What the browser island receives: one language, ready to render. */
export function exerciseView({ id, data, files }: LoadedExercise, locale: Locale): ExerciseView {
  const common = { id, prompt: data.prompt[locale], hints: data.hints.map((h) => h[locale]) };
  switch (data.kind) {
    case 'code': {
      const { starter, solution, tests } = files!;
      const goals = testNames(tests).map((test) => ({ test, text: data.goals[test]?.[locale] ?? test }));
      return { ...common, kind: 'code', starter, tests, goals, solution };
    }
    case 'quiz':
      return { ...common, kind: 'quiz', options: data.options.map((o) => o[locale]), answer: data.answer, explain: data.explain?.[locale] ?? null };
    case 'fill':
      return { ...common, kind: 'fill', parts: data.code.split(BLANK), answers: data.answers, solution: filledCode(data.code, data.answers) };
    case 'order':
      return { ...common, kind: 'order', lines: data.lines, solution: orderedCode(data.lines) };
  }
}
