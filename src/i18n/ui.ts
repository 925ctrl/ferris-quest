export const locales = ['es', 'en'] as const;
export type Locale = (typeof locales)[number];

export const ui = {
  es: {
    'site.tagline': 'Aprende Rust de cero a senior, misión a misión.',
    'nav.map': 'Mapa',
    'nav.lessons': 'Lecciones',
    'lang.switch': 'English',
    'home.start': 'Empezar la aventura',
    'home.wip': 'El mundo se está construyendo. Pronto: mapa, misiones y Ferris como guía.',
    'lesson.zone': 'Zona',
    'lesson.missions': 'Misiones de esta lección',
    'footer.disclaimer': 'Ferris Quest es un proyecto independiente, no afiliado con el Rust Project ni la Rust Foundation.',
    'footer.license': 'Código MIT · Contenido CC BY-SA 4.0',
  },
  en: {
    'site.tagline': 'Learn Rust from zero to senior, one quest at a time.',
    'nav.map': 'Map',
    'nav.lessons': 'Lessons',
    'lang.switch': 'Español',
    'home.start': 'Start the adventure',
    'home.wip': 'The world is being built. Coming soon: map, quests and Ferris as your guide.',
    'lesson.zone': 'Zone',
    'lesson.missions': 'Missions in this lesson',
    'footer.disclaimer': 'Ferris Quest is an independent project, not affiliated with the Rust Project or the Rust Foundation.',
    'footer.license': 'Code MIT · Content CC BY-SA 4.0',
  },
} as const satisfies Record<Locale, Record<string, string>>;

export type UiKey = keyof (typeof ui)['es'];

export function useTranslations(locale: Locale) {
  return (key: UiKey) => ui[locale][key];
}

export function isLocale(value: string | undefined): value is Locale {
  return locales.includes(value as Locale);
}

/** The same page in the other language: /es/learn/x -> /en/learn/x */
export function otherLocalePath(pathname: string, target: Locale) {
  return pathname.replace(/^\/(es|en)(?=\/|$)/, `/${target}`);
}
