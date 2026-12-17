import type { CollectionEntry } from 'astro:content';
import type { Locale } from '../i18n/ui.ts';

type Lesson = CollectionEntry<'lessons'>;

/** Entry ids look like "es/01-starter-village/03-hello-world". */
export function lessonLocale(lesson: Lesson): string {
  return lesson.id.split('/')[0];
}

/** Locale-independent path, identical in both languages: "01-starter-village/03-hello-world". */
export function lessonSlug(lesson: Lesson): string {
  return lesson.id.split('/').slice(1).join('/');
}

export function lessonsFor(all: Lesson[], locale: Locale): Lesson[] {
  return all
    .filter((l) => lessonLocale(l) === locale)
    // Within a zone the boss always comes last, whatever its order number.
    .sort((a, b) => a.data.zone - b.data.zone || Number(a.data.boss) - Number(b.data.boss) || a.data.order - b.data.order);
}
