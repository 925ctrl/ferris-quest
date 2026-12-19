import { defineCollection } from 'astro:content';
import { file, glob } from 'astro/loaders';
import { z } from 'astro/zod';
import { sprites } from './engine/sprites.ts';

const localized = z.object({ es: z.string(), en: z.string() });

// The 12 zones of the world map, in order. Engine data, not course text, but the names
// are part of the course, so they live in content/ next to the lessons.
const zones = defineCollection({
  loader: file('./content/zones.yaml'),
  schema: z.object({
    number: z.number().int().min(1),
    sprite: z.string().refine((s) => Object.hasOwn(sprites, s), 'unknown sprite'),
    map: z.object({ x: z.number().int().min(0).max(23), y: z.number().int().min(0).max(15) }),
    name: localized,
    blurb: localized,
  }),
});

// Lessons live outside src/ so the course content stays separate from the engine.
// The id is "<locale>/<NN>-<zone-id>/<lesson-file>"; scripts/verify-content.ts checks
// that both locales hold the same lessons with the same structure, and that the
// folder matches a zone in zones.yaml.
const lessons = defineCollection({
  loader: glob({ pattern: '**/*.md', base: './content/lessons' }),
  schema: z.object({
    title: z.string(),
    summary: z.string(),
    zone: z.number().int().min(1),
    order: z.number().int().min(1),
    xp: z.number().int().positive(),
    /** The zone's final, integrating quest. At most one per zone. */
    boss: z.boolean().default(false),
    exercises: z.array(z.string()).default([]),
  }),
});

// Bilingual glossary: the term stays in English, as in the lessons. `lesson` is a lesson path
// ("<NN>-<zone-id>/<lesson-file>"); scripts/verify-content.ts checks that it exists.
const glossary = defineCollection({
  loader: file('./content/glossary.yaml'),
  schema: z.object({
    term: z.string(),
    lesson: z.string(),
    es: z.string(),
    en: z.string(),
  }),
});

export const collections = { zones, lessons, glossary };
