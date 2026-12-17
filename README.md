# Ferris Quest 🦀

Aprende Rust de cero a senior, misión a misión · Learn Rust from zero to senior, one quest at a time.

A free, static, bilingual (ES/EN) course with a 2D pixel-art game world.
Independent project, not affiliated with the Rust Project or the Rust Foundation.

## Layout

| Path | What |
| --- | --- |
| `content/zones.yaml` | The 12 zones of the world map: number, name, map position, sprite. |
| `content/lessons/{es,en}/<NN>-<zone-id>/<lesson>.md` | Lessons. Spanish is the source; English mirrors it 1:1. `boss: true` marks a zone's final quest. |
| `content/exercises/<id>/` | `starter.rs`, `solution.rs`, `tests.rs`, shared by both languages. |
| `src/engine/` | Framework-free game rules: progress, XP/levels, soft locking, save files; pixel-art sprites. |
| `src/components/` | Preact islands: HUD, world map, zone map, avatar picker, quest completion. |
| `src/` (rest) | Astro pages, layout and i18n. |
| `tests/` | Unit tests for `src/engine` (`npm test`). |
| `scripts/verify-content.ts` | Proves every piece of Rust in the course is correct. |

## Every piece of Rust is machine-checked

`npm run verify` (needs `rustc`, version pinned in `rust-toolchain.toml`) fails if:

- a ```` ```rust ```` block does not compile or panics when run;
- a ```` ```rust compile_fail=E0423 ```` block compiles, or fails with a different error;
- a ```` ```rust should_panic ```` block does not panic (```` ```rust no_run ```` only compiles);
- an exercise solution fails its tests, or its starter already passes them;
- a lesson is missing in one language, or its frontmatter (`zone`, `order`, `xp`, `boss`, `exercises`) or Rust blocks differ;
- a lesson folder is not a zone from `zones.yaml`, two lessons share an `order`, or a zone has more than one boss.

Blocks without `fn main` are compiled as a library. Warnings are errors.
Exercises are checked exactly as the browser runs them in the Rust Playground: `starter|solution + tests` as a library with `--test`.

CI runs verify, unit tests, type-check and build; it deploys to Cloudflare Pages only when all pass.

## Develop

```sh
npm install
npm run verify
npm test
npm run dev
```

## Progress

Progress lives in `localStorage` (`ferris-quest:progress`) as versioned JSON, the same format the inventory exports and imports.
Imports are validated and never applied partially. Changing the shape means bumping `VERSION` and adding a step to `migrate` in `src/engine/progress.ts`.

## License

Code: MIT (`LICENSE`). Course content in `content/`: CC BY-SA 4.0 (`content/LICENSE.md`).
Ferris the crab by Karen Rustad Tölva, CC0.
