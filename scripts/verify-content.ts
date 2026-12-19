// Verifies every piece of Rust in the course, plus ES/EN parity.
// Nobody reviews the content by hand, so this script is the source of truth:
//   - every ```rust block in a lesson compiles (and runs without panicking, or passes
//     its #[test] functions and doc examples if it is a library), unless it is marked as an
//     intentional failure;
//   - every exercise.yaml is valid; every code solution passes its tests, every starter
//     does NOT, and every #[test] has a goal for the learner; every fill-in and
//     ordering exercise, once solved, compiles and runs;
//   - every lesson exists in both languages with the same structure;
//   - every lesson sits in a zone folder from content/zones.yaml, with at most one boss per zone.
//   - every glossary entry links to an existing lesson, with unique ids and terms, in both languages;
//   - code that uses `tokio::` is built with Cargo against the tokio crate instead of bare rustc;
//   - code that defines a procedural macro is built as a proc-macro crate, and its doc examples
//     (which use the macro) must exist and pass.
// Usage: node scripts/verify-content.ts
import { execFile } from 'node:child_process';
import { mkdir, mkdtemp, readdir, readFile, rm, writeFile, access } from 'node:fs/promises';
import { availableParallelism, tmpdir } from 'node:os';
import { join, relative } from 'node:path';
import { promisify } from 'node:util';
import { parse as parseYaml } from 'yaml';
import { filledCode, orderedCode, readExercise, testNames, type LoadedExercise } from '../src/lib/exercises.ts';

const run = promisify(execFile);
const ROOT = new URL('..', import.meta.url).pathname;
const LESSONS = join(ROOT, 'content/lessons');
const EXERCISES = join(ROOT, 'content/exercises');
const ZONES = join(ROOT, 'content/zones.yaml');
const GLOSSARY = join(ROOT, 'content/glossary.yaml');
const LOCALES = ['es', 'en'] as const;
const EDITION = '2024';
const RUN_TIMEOUT_MS = 10_000;

type Block = { info: string; code: string; line: number };
type Lesson = { file: string; key: string; data: Record<string, unknown>; blocks: Block[] };
type Job = { label: string; task: () => Promise<string | null> };

// ---------- parsing ----------

async function walk(dir: string): Promise<string[]> {
  const out: string[] = [];
  for (const entry of await readdir(dir, { withFileTypes: true })) {
    const p = join(dir, entry.name);
    if (entry.isDirectory()) out.push(...(await walk(p)));
    else if (entry.name.endsWith('.md')) out.push(p);
  }
  return out;
}

function parseLesson(file: string, source: string, locale: string): Lesson {
  const fm = /^---\n([\s\S]*?)\n---\n/.exec(source);
  if (!fm) throw new Error(`${file}: missing frontmatter`);
  const data = parseYaml(fm[1]) as Record<string, unknown>;
  const blocks: Block[] = [];
  const lines = source.split('\n');
  for (let i = 0; i < lines.length; i++) {
    const open = /^```(.*?)\s*$/.exec(lines[i]);
    if (!open) continue;
    const start = i;
    const body: string[] = [];
    while (++i < lines.length && lines[i] !== '```') body.push(lines[i]);
    if (i >= lines.length) throw new Error(`${file}:${start + 1}: unclosed code fence`);
    blocks.push({ info: open[1], code: body.join('\n'), line: start + 1 });
  }
  return { file, key: relative(join(LESSONS, locale), file), data, blocks };
}

// Fence info for Rust (language, then one optional attribute after a space):
//   rust | rust no_run | rust should_panic | rust compile_fail=E0382
function rustMode(info: string): { mode: 'run' | 'no_run' | 'should_panic' | 'compile_fail'; code?: string } | null {
  const [lang, ...attrs] = info.split(/\s+/);
  if (lang !== 'rust') return null;
  if (attrs.length === 0) return { mode: 'run' };
  if (attrs.length === 1 && attrs[0] === 'no_run') return { mode: 'no_run' };
  if (attrs.length === 1 && attrs[0] === 'should_panic') return { mode: 'should_panic' };
  const cf = attrs.length === 1 && /^compile_fail=(E\d{4})$/.exec(attrs[0]);
  if (cf) return { mode: 'compile_fail', code: cf[1] };
  throw new Error(`unsupported rust fence "${info}" (use rust, rust no_run, rust should_panic or rust compile_fail=EXXXX)`);
}

// ---------- rust ----------

async function rustc(dir: string, src: string, args: string[]) {
  const file = join(dir, 'main.rs');
  await writeFile(file, src);
  try {
    await run('rustc', ['--edition', EDITION, '-D', 'warnings', '-o', join(dir, 'bin'), ...args, file], { cwd: dir });
    return { ok: true, stderr: '' };
  } catch (e) {
    return { ok: false, stderr: String((e as { stderr?: string }).stderr ?? e) };
  }
}

async function exec(dir: string) {
  try {
    const { stdout } = await run(join(dir, 'bin'), [], { cwd: dir, timeout: RUN_TIMEOUT_MS });
    return { ok: true, out: stdout };
  } catch (e) {
    const err = e as { stdout?: string; stderr?: string };
    return { ok: false, out: `${err.stdout ?? ''}${err.stderr ?? String(e)}` };
  }
}

// A ``` fence inside a doc comment: an example that `cargo test` runs as a doc test.
const DOC_EXAMPLE = /^\s*\/\/[/!] ```/m;

/** Runs the doc examples of a library with rustdoc, as `cargo test` would. Examples import the
 *  library by name (`use smithy::forge;`), so the crate is named after the first such `use`. */
async function rustdocTest(dir: string, src: string): Promise<string | null> {
  const used = [...src.matchAll(/^\s*\/\/[/!]\s*(?:#\s+)?use (\w+)::/gm)].map((m) => m[1]);
  const crate = used.find((c) => !['std', 'core', 'alloc'].includes(c)) ?? 'lesson';
  const file = join(dir, `${crate}.rs`);
  await writeFile(file, src);
  const rlib = join(dir, `lib${crate}.rlib`);
  try {
    await run('rustc', ['--edition', EDITION, '--crate-type', 'lib', '--crate-name', crate, '-o', rlib, file], { cwd: dir });
    const args = ['--edition', EDITION, '--test', '--crate-name', crate, '-L', dir, '--extern', `${crate}=${rlib}`, file];
    await run('rustdoc', args, { cwd: dir, timeout: RUN_TIMEOUT_MS * 3 });
    return null;
  } catch (e) {
    const err = e as { stdout?: string; stderr?: string };
    return `${err.stdout ?? ''}${err.stderr ?? String(e)}`;
  }
}

async function inTemp<T>(fn: (dir: string) => Promise<T>): Promise<T> {
  const dir = await mkdtemp(join(tmpdir(), 'fq-'));
  try {
    return await fn(dir);
  } finally {
    await rm(dir, { recursive: true, force: true });
  }
}

function blockJob(lesson: Lesson, block: Block): Job | null {
  const label = `${relative(ROOT, lesson.file)}:${block.line}`;
  let mode;
  try {
    mode = rustMode(block.info);
  } catch (e) {
    return { label, task: async () => (e as Error).message };
  }
  return mode && snippetJob(label, block.code, mode);
}

/** Compiles `code` (as a binary if it has `fn main`, else as a library) and checks it behaves as `mode` says.
 *  A library with #[test] functions is built as a test harness and its tests must pass. */
function rustJob(label: string, code: string, mode: NonNullable<ReturnType<typeof rustMode>>): Job {
  const crateType = /\bfn main\s*\(/.test(code) ? 'bin' : /#\[test\]/.test(code) && mode.mode === 'run' ? 'test' : 'lib';
  return {
    label,
    task: () =>
      inTemp(async (dir) => {
        const res = await rustc(dir, code, crateType === 'test' ? ['--test'] : ['--crate-type', crateType]);
        if (mode.mode === 'compile_fail') {
          if (res.ok) return `expected compile error ${mode.code}, but it compiled`;
          if (!res.stderr.includes(`error[${mode.code}]`)) return `expected error[${mode.code}], got:\n${res.stderr}`;
          return null;
        }
        if (!res.ok) return `does not compile:\n${res.stderr}`;
        if (crateType !== 'bin' && mode.mode === 'run' && DOC_EXAMPLE.test(code)) {
          const doc = await rustdocTest(dir, code);
          if (doc) return `doc examples fail:\n${doc}`;
        }
        if (crateType === 'lib' || mode.mode === 'no_run') return null;
        const out = await exec(dir);
        if (mode.mode === 'should_panic') return out.ok ? 'expected a panic, but it ran fine' : null;
        return out.ok ? null : `panicked or failed at runtime:\n${out.out}`;
      }),
  };
}

function exerciseJobs({ id, data, files }: LoadedExercise): Job[] {
  switch (data.kind) {
    case 'quiz':
      return [];
    case 'fill':
      return [snippetJob(`exercise ${id}: filled-in code runs`, filledCode(data.code, data.answers), { mode: 'run' })];
    case 'order':
      return [snippetJob(`exercise ${id}: ordered lines run`, orderedCode(data.lines), { mode: 'run' })];
    case 'code':
      return codeJobs(id, files!, Object.keys(data.goals));
  }
}

// The browser sends `starter|solution + tests` to the Playground as a lib with tests: true.
// Mirror that exactly here.
function codeJobs(id: string, files: { starter: string; solution: string; tests: string }, goals: string[]): Job[] {
  const runTests = (src: string) =>
    inTemp(async (tmp) => {
      const res = await rustc(tmp, src, ['--test']);
      if (!res.ok) return { compiled: false, passed: false, log: res.stderr };
      const out = await exec(tmp);
      return { compiled: true, passed: out.ok, log: out.out };
    });
  const tests = testNames(files.tests);
  return [
    {
      label: `exercise ${id}: every test has a goal`,
      task: async () => {
        if (tests.length === 0) return 'tests.rs has no #[test] functions';
        const missing = tests.filter((t) => !goals.includes(t));
        const extra = goals.filter((g) => !tests.includes(g));
        if (missing.length) return `goals missing for: ${missing.join(', ')}`;
        if (extra.length) return `goals for tests that do not exist: ${extra.join(', ')}`;
        return null;
      },
    },
    {
      label: `exercise ${id}: solution passes`,
      task: async () => {
        const r = await runTests(`${files.solution}\n${files.tests}`);
        return r.passed ? null : r.compiled ? `tests fail:\n${r.log}` : `does not compile:\n${r.log}`;
      },
    },
    {
      label: `exercise ${id}: starter fails`,
      task: async () => {
        const r = await runTests(`${files.starter}\n${files.tests}`);
        return r.passed ? 'starter already passes the tests: the exercise teaches nothing' : null;
      },
    },
  ];
}

// ---------- tokio ----------
// rustc alone cannot build code that uses the tokio crate, so snippets that mention `tokio::`
// are built as binaries of one cached Cargo project that depends on tokio. Cargo builds are
// serialized (they share one target folder); the first one downloads and compiles tokio.

type Mode = NonNullable<ReturnType<typeof rustMode>>;

/** Lesson blocks and fill/order exercises: plain rustc, Cargo + tokio when the code uses tokio,
 *  or a proc-macro crate when the code defines a procedural macro. */
function snippetJob(label: string, code: string, mode: Mode): Job {
  if (PROC_MACRO.test(code)) return procMacroJob(label, code, mode);
  return /\btokio::/.test(code) ? tokioJob(label, code, mode) : rustJob(label, code, mode);
}

// ---------- proc macros ----------
// A procedural macro lives in its own crate of type proc-macro and cannot be used in that same
// crate, so a snippet that defines one shows its use in doc examples (as real macro crates do).
// It is compiled as a proc-macro crate and rustdoc runs those examples against it.

const PROC_MACRO = /#\[proc_macro(?:_derive|_attribute)?\b/;

function procMacroJob(label: string, code: string, mode: Mode): Job {
  return {
    label,
    task: () =>
      inTemp(async (dir) => {
        if (mode.mode !== 'run') return 'proc-macro snippets support only plain ```rust fences';
        if (!DOC_EXAMPLE.test(code)) return 'a proc-macro snippet must show its use in a doc example';
        const crate = /^\s*\/\/[/!]\s*(?:#\s+)?use (\w+)::/m.exec(code)?.[1] ?? 'lesson';
        const file = join(dir, `${crate}.rs`);
        const out = join(dir, 'out');
        await writeFile(file, code);
        const common = ['--edition', EDITION, '--crate-type', 'proc-macro', '--crate-name', crate, '--extern', 'proc_macro'];
        try {
          await run('rustc', [...common, '-D', 'warnings', '--out-dir', out, file], { cwd: dir });
        } catch (e) {
          return `does not compile:\n${String((e as { stderr?: string }).stderr ?? e)}`;
        }
        const lib = (await readdir(out)).find((f) => f.startsWith(`lib${crate}.`) || f.startsWith(`${crate}.`));
        if (!lib) return 'proc-macro build produced no library';
        try {
          await run('rustdoc', [...common, '--test', '-L', out, '--extern', `${crate}=${join(out, lib)}`, file], {
            cwd: dir,
            timeout: RUN_TIMEOUT_MS * 3,
          });
          return null;
        } catch (e) {
          const err = e as { stdout?: string; stderr?: string };
          return `doc examples fail:\n${err.stdout ?? ''}${err.stderr ?? String(e)}`;
        }
      }),
  };
}

const TOKIO_PROJECT = join(tmpdir(), 'ferris-quest-tokio');
const TOKIO_MANIFEST = `[package]
name = "fq-tokio"
version = "0.0.0"
edition = "${EDITION}"
publish = false

[dependencies]
tokio = { version = "1", features = ["full"] }
`;
let cargoQueue: Promise<unknown> = Promise.resolve();
let tokioBins = 0;

/** Runs `fn` after every Cargo build queued before it. */
function serialized<T>(fn: () => Promise<T>): Promise<T> {
  const next = cargoQueue.then(fn, fn);
  cargoQueue = next.catch(() => undefined);
  return next;
}

function tokioJob(label: string, code: string, mode: Mode): Job {
  const bin = `snippet${tokioBins++}`;
  return {
    label,
    task: async () => {
      if (mode.mode === 'should_panic') return 'should_panic is not supported for tokio snippets';
      if (!/\bfn main\s*\(/.test(code)) return 'tokio snippets must have a `fn main`';
      const src = join(TOKIO_PROJECT, 'src', 'bin', `${bin}.rs`);
      const built = await serialized(async () => {
        await mkdir(join(TOKIO_PROJECT, 'src', 'bin'), { recursive: true });
        await writeFile(join(TOKIO_PROJECT, 'Cargo.toml'), TOKIO_MANIFEST);
        await writeFile(src, code);
        try {
          await run('cargo', ['build', '--quiet', '--bin', bin], {
            cwd: TOKIO_PROJECT,
            env: { ...process.env, RUSTFLAGS: '-D warnings' },
            timeout: 600_000,
            maxBuffer: 16 * 1024 * 1024,
          });
          return { ok: true, stderr: '' };
        } catch (e) {
          return { ok: false, stderr: String((e as { stderr?: string }).stderr ?? e) };
        } finally {
          await rm(src, { force: true });
        }
      });
      if (mode.mode === 'compile_fail') {
        if (built.ok) return `expected compile error ${mode.code}, but it compiled`;
        return built.stderr.includes(`error[${mode.code}]`) ? null : `expected error[${mode.code}], got:\n${built.stderr}`;
      }
      if (!built.ok) return `does not compile:\n${built.stderr}`;
      if (mode.mode === 'no_run') return null;
      try {
        await run(join(TOKIO_PROJECT, 'target', 'debug', bin), [], { timeout: RUN_TIMEOUT_MS });
        return null;
      } catch (e) {
        const err = e as { stdout?: string; stderr?: string };
        return `panicked or failed at runtime:\n${err.stdout ?? ''}${err.stderr ?? String(e)}`;
      }
    },
  };
}

// ---------- parity ----------

const PARITY_FIELDS = ['zone', 'order', 'xp', 'boss', 'exercises'] as const;

function parityErrors(byLocale: Record<string, Map<string, Lesson>>): string[] {
  const errors: string[] = [];
  const [base, ...others] = LOCALES;
  const keys = new Set(LOCALES.flatMap((l) => [...byLocale[l].keys()]));
  for (const key of keys) {
    const a = byLocale[base].get(key);
    for (const other of others) {
      const b = byLocale[other].get(key);
      if (!a || !b) {
        errors.push(`${key}: missing in ${!a ? base : other}`);
        continue;
      }
      for (const f of PARITY_FIELDS) {
        if (JSON.stringify(a.data[f]) !== JSON.stringify(b.data[f]))
          errors.push(`${key}: frontmatter "${f}" differs between ${base} and ${other}`);
      }
      const shape = (l: Lesson) => l.blocks.filter((x) => x.info.startsWith('rust')).map((x) => `[${x.info}]`).join(' ');
      if (shape(a) !== shape(b)) errors.push(`${key}: rust code blocks differ between ${base} (${shape(a)}) and ${other} (${shape(b)})`);
    }
  }
  return errors;
}

// ---------- zones ----------

type Zone = { id: string; number: number };

// Lessons live in "<NN>-<zone-id>/"; NN must be the zone's number and the lesson's `zone`.
function zoneErrors(zones: Zone[], lessons: Map<string, Lesson>): string[] {
  const errors: string[] = [];
  zones.forEach((z, i) => {
    if (z.number !== i + 1) errors.push(`zones.yaml: zone ${z.id} has number ${z.number}, expected ${i + 1} (keep them in order)`);
  });
  const folders = new Map(zones.map((z) => [`${String(z.number).padStart(2, '0')}-${z.id}`, z]));
  const bosses = new Map<number, string[]>();
  const orders = new Map<string, string>();
  for (const [key, lesson] of lessons) {
    const folder = key.split('/')[0];
    const zone = folders.get(folder);
    if (!zone) {
      errors.push(`${key}: folder "${folder}" is not a zone in zones.yaml (expected NN-<zone-id>)`);
      continue;
    }
    if (lesson.data.zone !== zone.number) errors.push(`${key}: frontmatter zone ${lesson.data.zone} does not match folder ${folder}`);
    if (lesson.data.boss === true) bosses.set(zone.number, [...(bosses.get(zone.number) ?? []), key]);
    const order = `${zone.number}/${lesson.data.order}`;
    if (orders.has(order)) errors.push(`${key}: order ${lesson.data.order} already used by ${orders.get(order)}`);
    orders.set(order, key);
  }
  for (const [, keys] of bosses) if (keys.length > 1) errors.push(`more than one boss in a zone: ${keys.join(', ')}`);
  return errors;
}

// ---------- glossary ----------

type GlossaryEntry = { id?: unknown; term?: unknown; lesson?: unknown; es?: unknown; en?: unknown };

function glossaryErrors(entries: GlossaryEntry[], byLocale: Record<string, Map<string, Lesson>>): string[] {
  const errors: string[] = [];
  const ids = new Set<unknown>();
  const terms = new Set<string>();
  for (const e of entries) {
    const label = `entry ${String(e.id)}`;
    for (const f of ['id', 'term', 'lesson', ...LOCALES] as const) {
      if (typeof e[f] !== 'string' || !(e[f] as string).trim()) errors.push(`${label}: missing "${f}"`);
    }
    if (ids.has(e.id)) errors.push(`${label}: duplicate id`);
    ids.add(e.id);
    const term = String(e.term).toLowerCase();
    if (terms.has(term)) errors.push(`${label}: duplicate term "${e.term}"`);
    terms.add(term);
    for (const locale of LOCALES) {
      if (typeof e.lesson === 'string' && !byLocale[locale].has(`${e.lesson}.md`))
        errors.push(`${label}: lesson "${e.lesson}" does not exist in ${locale}`);
    }
  }
  return errors;
}

// ---------- main ----------

async function pool(jobs: Job[]): Promise<string[]> {
  const failures: string[] = [];
  let next = 0;
  const worker = async () => {
    while (next < jobs.length) {
      const job = jobs[next++];
      const err = await job.task().catch((e: Error) => e.message);
      if (err) failures.push(`✗ ${job.label}\n  ${err.replaceAll('\n', '\n  ')}`);
    }
  };
  await Promise.all(Array.from({ length: Math.min(availableParallelism(), jobs.length) }, worker));
  return failures;
}

async function exists(p: string) {
  return access(p).then(() => true, () => false);
}

const errors: string[] = [];
const jobs: Job[] = [];
const byLocale = Object.fromEntries(LOCALES.map((l) => [l, new Map<string, Lesson>()])) as Record<string, Map<string, Lesson>>;
const exerciseIds = new Set<string>();

for (const locale of LOCALES) {
  for (const file of await walk(join(LESSONS, locale))) {
    try {
      const lesson = parseLesson(file, await readFile(file, 'utf8'), locale);
      byLocale[locale].set(lesson.key, lesson);
      for (const block of lesson.blocks) {
        const job = blockJob(lesson, block);
        if (job) jobs.push(job);
      }
      for (const id of (lesson.data.exercises as string[] | undefined) ?? []) exerciseIds.add(id);
    } catch (e) {
      errors.push(`✗ ${(e as Error).message}`);
    }
  }
}

const allExercises = (await readdir(EXERCISES, { withFileTypes: true })).filter((d) => d.isDirectory()).map((d) => d.name);
for (const id of exerciseIds) {
  if (!(await exists(join(EXERCISES, id, 'exercise.yaml')))) {
    errors.push(`✗ exercise ${id}: missing exercise.yaml`);
    continue;
  }
  try {
    jobs.push(...exerciseJobs(await readExercise(ROOT, id)));
  } catch (e) {
    errors.push(`✗ ${(e as Error).message}`); // includes a missing starter.rs, solution.rs or tests.rs
  }
}
for (const id of allExercises) if (!exerciseIds.has(id)) errors.push(`✗ exercise ${id}: not used by any lesson`);

errors.push(...parityErrors(byLocale).map((e) => `✗ parity: ${e}`));
const zones = parseYaml(await readFile(ZONES, 'utf8')) as Zone[];
errors.push(...zoneErrors(zones, byLocale[LOCALES[0]]).map((e) => `✗ zones: ${e}`));
const glossary = parseYaml(await readFile(GLOSSARY, 'utf8')) as GlossaryEntry[];
errors.push(...glossaryErrors(glossary, byLocale).map((e) => `✗ glossary: ${e}`));
errors.push(...(await pool(jobs)));

const lessonCount = LOCALES.reduce((n, l) => n + byLocale[l].size, 0);
if (errors.length) {
  console.error(errors.join('\n\n'));
  console.error(`\n${errors.length} problem(s) in ${lessonCount} lessons / ${jobs.length} checks.`);
  process.exit(1);
}
console.log(`✓ ${lessonCount} lessons, ${exerciseIds.size} exercises, ${jobs.length} checks passed (rust edition ${EDITION}).`);
