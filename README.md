# Ferris Quest 🦀

Aprende Rust de cero a senior, misión a misión · Learn Rust from zero to senior, one quest at a time.

A free, static, bilingual (ES/EN) course with a 2D pixel-art game world.
Independent project, not affiliated with the Rust Project or the Rust Foundation.

## Layout

| Path | What |
| --- | --- |
| `content/zones.yaml` | The 12 zones of the world map: number, name, map position, sprite. |
| `content/lessons/{es,en}/<NN>-<zone-id>/<lesson>.md` | Lessons. Spanish is the source; English mirrors it 1:1. `boss: true` marks a zone's final quest. |
| `content/glossary.yaml` | Bilingual glossary: each term (in English) with its ES/EN explanation and the lesson that teaches it. Shown at `/<lang>/glossary/`. |
| `content/exercises/<id>/` | `exercise.yaml` (kind, ES/EN texts, hints) and, for `code`, `starter.rs`, `solution.rs`, `tests.rs`. See below. |
| `src/engine/` | Framework-free game rules: progress, XP/levels, soft locking, save files; pixel-art sprites. |
| `src/components/` | Preact islands: HUD, world map, zone map, avatar picker, challenges, code editor, quest completion. |
| `src/lib/exercises.ts` | Reads and validates exercises; shared by the build and the verifier. |
| `src/` (rest) | Astro pages, layout and i18n. |
| `tests/` | Unit tests for `src/engine` (`npm test`). |
| `scripts/verify-content.ts` | Proves every piece of Rust in the course is correct. |

## Every piece of Rust is machine-checked

`npm run verify` (needs `rustc`, version pinned in `rust-toolchain.toml`) fails if:

- a ```` ```rust ```` block does not compile or panics when run;
- a ```` ```rust compile_fail=E0423 ```` block compiles, or fails with a different error;
- a ```` ```rust should_panic ```` block does not panic (```` ```rust no_run ```` only compiles);
- an `exercise.yaml` is invalid, or a fill-in / ordering exercise does not run once solved;
- a code exercise's solution fails its tests, its starter already passes them, or a `#[test]` has no goal;
- a lesson is missing in one language, or its frontmatter (`zone`, `order`, `xp`, `boss`, `exercises`) or Rust blocks differ;
- a glossary entry links to a lesson that does not exist, lacks a text, or repeats an id or term;
- a lesson folder is not a zone from `zones.yaml`, two lessons share an `order`, or a zone has more than one boss.

Blocks without `fn main` are compiled as a library. Warnings are errors.
Code that uses `tokio::` (lesson blocks, fill-in and ordering exercises) is built with Cargo in a cached project that depends on tokio, so the first run needs network access; code exercises must use only `std`.
Code that defines a procedural macro (`#[proc_macro]`, `#[proc_macro_derive]`, `#[proc_macro_attribute]`) is built as a `proc-macro` crate, and must show its use in doc examples, which are run against it.
Exercises are checked exactly as the browser runs them in the Rust Playground: `starter|solution + tests` as a library with `--test`.

CI runs verify, unit tests, type-check and build on every push and pull request.
The site is a static Cloudflare Worker (`wrangler.jsonc`): Cloudflare builds and deploys `main` on every push, so merge only pull requests whose CI passed.

## Exercises

A lesson lists its challenges in `exercises:`; solving them all completes the quest (a lesson without any is marked done by hand).
Every text in `exercise.yaml` has `es` and `en`, and `` `backticks` `` render as code.

| `kind` | Fields | Checked by |
| --- | --- | --- |
| `quiz` | `options`, `answer` (index), `explain` | the browser |
| `fill` | `code` with `___` gaps, `answers` | the browser (whitespace-insensitive); verify runs the filled code |
| `order` | `lines` in the right order (shown shuffled) | the browser; verify runs the joined lines |
| `code` | `goals`: one text per `#[test]` in `tests.rs` | the Rust Playground (`/execute`, `tests: true`) |

All kinds take `prompt` and `hints`; for `fill`, `order` and `code` the solution unlocks after the last hint.

## Develop

```sh
npm install
npm run verify
npm test
npm run dev
```

## Progress

Progress lives in `localStorage` (`ferris-quest:progress`) as versioned JSON, the same format the inventory exports and imports.
Imports are validated and never applied partially. Version 2 added solved `exercises`; v1 saves are migrated on load. Changing the shape means bumping `VERSION` and adding a step to `migrate` in `src/engine/progress.ts`.

## Sound, accessibility and mobile

- Sound effects are synthesized with Web Audio (`src/components/sound.ts`, no audio files) and are off until the player turns them on in the HUD. The choice is a device setting (`ferris-quest:sound`), not part of save files.
- Text colors meet WCAG AA contrast, including code highlighting (Shiki's comment color is replaced in `astro.config.mjs`, CodeMirror's low-contrast One Dark colors in `CodeEditor.tsx`).
- Every page has a skip link to the main content; maps have a text list; dialogs are native `<dialog>`; motion stops with `prefers-reduced-motion`.
- Layouts are checked down to 320 px wide with no horizontal scrolling.

## License

Code: MIT (`LICENSE`). Course content in `content/`: CC BY-SA 4.0 (`content/LICENSE.md`).
Ferris the crab by Karen Rustad Tölva, CC0.
