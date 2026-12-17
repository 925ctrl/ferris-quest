# Ferris Quest 🦀

Aprende Rust de cero a senior, misión a misión · Learn Rust from zero to senior, one quest at a time.

A free, static, bilingual (ES/EN) course with a 2D pixel-art game world.
Independent project, not affiliated with the Rust Project or the Rust Foundation.

## Layout

| Path | What |
| --- | --- |
| `content/lessons/{es,en}/<zone>/<lesson>.md` | Lessons. Spanish is the source; English mirrors it 1:1. |
| `content/exercises/<id>/` | `starter.rs`, `solution.rs`, `tests.rs`, shared by both languages. |
| `src/` | The engine: Astro site, layout, i18n, (soon) map, HUD and exercise runner. |
| `scripts/verify-content.ts` | Proves every piece of Rust in the course is correct. |

## Every piece of Rust is machine-checked

`npm run verify` (needs `rustc`, version pinned in `rust-toolchain.toml`) fails if:

- a ```` ```rust ```` block does not compile or panics when run;
- a ```` ```rust compile_fail=E0423 ```` block compiles, or fails with a different error;
- a ```` ```rust should_panic ```` block does not panic (```` ```rust no_run ```` only compiles);
- an exercise solution fails its tests, or its starter already passes them;
- a lesson is missing in one language, or its frontmatter (`zone`, `order`, `xp`, `exercises`) or Rust blocks differ.

Blocks without `fn main` are compiled as a library. Warnings are errors.
Exercises are checked exactly as the browser runs them in the Rust Playground: `starter|solution + tests` as a library with `--test`.

CI runs verify, type-check and build; it deploys to Cloudflare Pages only when all pass.

## Develop

```sh
npm install
npm run verify
npm run dev
```

## License

Code: MIT (`LICENSE`). Course content in `content/`: CC BY-SA 4.0 (`content/LICENSE.md`).
Ferris the crab by Karen Rustad Tölva, CC0.
