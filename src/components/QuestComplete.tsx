import { useState } from 'preact/hooks';
import type { ExerciseView } from '../engine/exercises.ts';
import { completeQuest, exercisesSolved, solveExercise, type Quest, type Reward } from '../engine/progress.ts';
import { useTranslations, type Locale } from '../i18n/ui.ts';
import { Dialog } from './Dialog.tsx';
import { Exercise } from './Exercises.tsx';
import { badgeLabel } from './Hud.tsx';
import { play } from './sound.ts';
import { Sprite } from './Sprite.tsx';
import { getProgress, setProgress, useProgress } from './store.ts';

type Props = {
  locale: Locale;
  quest: Quest;
  exercises: ExerciseView[];
  zoneId: string;
  zoneNames: Record<string, string>;
  next: { href: string; title: string } | null;
  zoneHref: string;
};

/**
 * The lesson's challenges and its reward. Solving the last challenge completes the quest;
 * a lesson without challenges (reading only, or a self-marked local project) is completed by hand.
 */
export function QuestComplete({ locale, quest, exercises, zoneId, zoneNames, next, zoneHref }: Props) {
  const t = useTranslations(locale);
  const { progress, ready } = useProgress();
  const [reward, setReward] = useState<Reward | null>(null);
  const done = Boolean(progress.quests[quest.slug]);
  const ids = exercises.map((e) => e.id);
  const solved = exercisesSolved(progress, ids);

  const complete = (p = getProgress()) => {
    const result = completeQuest(p, quest, zoneId);
    setProgress(result.progress);
    setReward(result.reward);
    if (result.reward) play(result.reward.levelUp ? 'levelUp' : 'quest');
  };

  // Reads the store's current copy, not this render's: two challenges may be solved before a re-render.
  const solve = (id: string) => {
    const p = solveExercise(getProgress(), id);
    if (exercisesSolved(p, ids) === ids.length) complete(p);
    else {
      setProgress(p);
      play('right');
    }
  };

  return (
    <div class="quest-complete">
      {exercises.length > 0 && (
        <>
          <h2>{t('ex.title')}</h2>
          {exercises.map((ex, i) => (
            <Exercise key={ex.id} ex={ex} n={i + 1} solved={ready && progress.exercises.includes(ex.id)} t={t} onSolve={() => solve(ex.id)} />
          ))}
        </>
      )}
      {done ? (
        <p class="pixel done">
          <Sprite name="star" size={20} /> {t('lesson.completed')}
        </p>
      ) : exercises.length > 0 ? (
        <p class="pixel">{t('ex.progress', { n: ready ? solved : 0, total: exercises.length, xp: quest.xp })}</p>
      ) : (
        <>
          <p>{t('lesson.completeNote')}</p>
          <button type="button" class="sign" onClick={() => complete()} disabled={!ready}>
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
