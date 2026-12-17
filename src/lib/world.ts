// Builds the serializable world (zones + their quests) that the map islands render.
import { getCollection } from 'astro:content';
import type { Locale } from '../i18n/ui.ts';
import type { Quest } from '../engine/progress.ts';
import type { SpriteName } from '../engine/sprites.ts';
import { lessonSlug, lessonsFor } from './lessons.ts';

export type QuestView = Quest & { title: string; summary: string; href: string };

export type ZoneView = {
  id: string;
  number: number;
  sprite: SpriteName;
  map: { x: number; y: number };
  name: string;
  blurb: string;
  href: string;
  quests: QuestView[];
};

export async function loadWorld(locale: Locale): Promise<ZoneView[]> {
  const lessons = lessonsFor(await getCollection('lessons'), locale);
  const zones = await getCollection('zones');
  return zones
    .map((z) => ({
      id: z.id,
      number: z.data.number,
      sprite: z.data.sprite as SpriteName,
      map: z.data.map,
      name: z.data.name[locale],
      blurb: z.data.blurb[locale],
      href: `/${locale}/zone/${z.id}/`,
      quests: lessons
        .filter((l) => l.data.zone === z.data.number)
        .map((l) => ({
          slug: lessonSlug(l),
          zone: l.data.zone,
          xp: l.data.xp,
          boss: l.data.boss,
          title: l.data.title,
          summary: l.data.summary,
          href: `/${locale}/learn/${lessonSlug(l)}/`,
        })),
    }))
    .sort((a, b) => a.number - b.number);
}
