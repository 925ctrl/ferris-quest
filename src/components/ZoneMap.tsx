import { nextQuest } from '../engine/progress.ts';
import { useTranslations, type Locale } from '../i18n/ui.ts';
import type { ZoneView } from '../lib/world.ts';
import { FerrisSays } from './Ferris.tsx';
import { Sprite } from './Sprite.tsx';
import { useProgress } from './store.ts';

/** A zone's own map: a winding path of quests that ends at the boss. */
export function ZoneMap({ locale, zone }: { locale: Locale; zone: ZoneView }) {
  const t = useTranslations(locale);
  const { progress, ready } = useProgress();
  const next = nextQuest(progress, zone.quests);

  if (zone.quests.length === 0) return <FerrisSays name={t('ferris.name')}>{t('zone.empty')}</FerrisSays>;

  return (
    <div class="zone-map">
      {ready && <FerrisSays name={t('ferris.name')}>{next ? t('ferris.next', { quest: next.title }) : t('ferris.zoneDone')}</FerrisSays>}
      <ol class="quest-path">
        {zone.quests.map((q, i) => {
          const done = Boolean(progress.quests[q.slug]);
          const isNext = q === next;
          return (
            <li key={q.slug} class={[done && 'done', isNext && 'next', q.boss && 'boss', i % 2 ? 'right' : 'left'].filter(Boolean).join(' ')}>
              <a href={q.href} class="quest-node parchment" aria-current={isNext ? 'step' : undefined}>
                <span class="marker" aria-hidden="true">
                  {q.boss ? <Sprite name="skull" size={30} /> : done ? <Sprite name="star" size={26} /> : <span class="pixel">{i + 1}</span>}
                  {isNext && ready && progress.avatar && <Sprite class="here" name="avatar" avatar={progress.avatar} size={24} />}
                </span>
                <span>
                  <strong class="pixel">
                    {q.boss && `${t('zone.boss')}: `}
                    {q.title}
                  </strong>
                  <small>{q.summary}</small>
                  <small class="state">
                    +{q.xp} XP{done ? ` · ${t('quest.done')}` : isNext ? ` · ${t('quest.next')}` : ''}
                  </small>
                </span>
              </a>
            </li>
          );
        })}
      </ol>
    </div>
  );
}
