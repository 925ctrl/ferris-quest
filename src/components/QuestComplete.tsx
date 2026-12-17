import { useState } from 'preact/hooks';
import { completeQuest, type Quest, type Reward } from '../engine/progress.ts';
import { useTranslations, type Locale } from '../i18n/ui.ts';
import { Dialog } from './Dialog.tsx';
import { badgeLabel } from './Hud.tsx';
import { Sprite } from './Sprite.tsx';
import { setProgress, useProgress } from './store.ts';

type Props = { locale: Locale; quest: Quest; zoneId: string; zoneNames: Record<string, string>; next: { href: string; title: string } | null; zoneHref: string };

/**
 * Finishes a lesson and pays its reward. Until milestone 3 wires exercises to it,
 * the player marks the quest done by hand.
 */
export function QuestComplete({ locale, quest, zoneId, zoneNames, next, zoneHref }: Props) {
  const t = useTranslations(locale);
  const { progress, ready } = useProgress();
  const [reward, setReward] = useState<Reward | null>(null);
  const done = Boolean(progress.quests[quest.slug]);

  const complete = () => {
    const result = completeQuest(progress, quest, zoneId);
    setProgress(result.progress);
    setReward(result.reward);
  };

  return (
    <div class="quest-complete">
      {done ? (
        <p class="pixel done">
          <Sprite name="star" size={20} /> {t('lesson.completed')}
        </p>
      ) : (
        <>
          <p>{t('lesson.completeNote')}</p>
          <button type="button" class="sign" onClick={complete} disabled={!ready}>
            {t('lesson.complete')} · +{quest.xp} XP
          </button>
        </>
      )}
      <Dialog open={reward !== null} onClose={() => setReward(null)} label={t('reward.title')}>
        {reward && (
          <div class="reward">
            <h2>{t('reward.title')}</h2>
            <p class="pixel loot">
              <span>+{reward.xp} XP</span>
              <span>
                <Sprite name="coin" size={18} /> +{reward.coins}
              </span>
            </p>
            {reward.levelUp && <p class="pixel">{t('reward.levelUp', { level: reward.levelUp })}</p>}
            {reward.badges.map((b) => (
              <p key={b}>
                <Sprite name="badge" size={24} /> {t('reward.badge', { badge: badgeLabel(t, zoneNames, b) })}
              </p>
            ))}
            <div class="row">
              {next && (
                <a class="sign" href={next.href}>
                  {t('quest.next')}: {next.title}
                </a>
              )}
              <a class="sign" href={zoneHref}>
                {t('lesson.back')}
              </a>
            </div>
          </div>
        )}
      </Dialog>
    </div>
  );
}
