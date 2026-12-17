import { defineCollection } from 'astro:content';
import { glob } from 'astro/loaders';
import { z } from 'astro/zod';

// Lessons live outside src/ so the course content stays separate from the engine.
// The id is "<locale>/<zone-folder>/<lesson-file>"; scripts/verify-content.ts checks
// that both locales hold the same lessons with the same structure.
const lessons = defineCollection({
  loader: glob({ pattern: '**/*.md', base: './content/lessons' }),
  schema: z.object({
    title: z.string(),
    summary: z.string(),
    zone: z.number().int().min(1),
    order: z.number().int().min(1),
    xp: z.number().int().positive(),
    exercises: z.array(z.string()).default([]),
  }),
});

export const collections = { lessons };
