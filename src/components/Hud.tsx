import { useRef, useState } from 'preact/hooks';
import { emptyProgress, parseProgress, serializeProgress, totals } from '../engine/progress.ts';
import { useTranslations, type Locale } from '../i18n/ui.ts';
import { AvatarPicker } from './AvatarPicker.tsx';
import { Dialog } from './Dialog.tsx';
import { FerrisSays } from './Ferris.tsx';
import { Sprite } from './Sprite.tsx';
import { setProgress, setSoundOn, useProgress, useSoundOn } from './store.ts';

type Props = { locale: Locale; zoneNames: Record<string, string> };

export function badgeLabel(t: ReturnType<typeof useTranslations>, zoneNames: Record<string, string>, badge: string) {
  if (badge === 'first-quest') return t('badge.first-quest');
  if (badge.startsWith('boss-')) return t('badge.boss', { zone: zoneNames[badge.slice(5)] ?? badge.slice(5) });
  return badge;
}

/** Top bar: avatar, level with XP bar, coins and the inventory (avatar, badges, save game). */
export function Hud({ locale, zoneNames }: Props) {
  const t = useTranslations(locale);
  const { progress, ready, storageOk } = useProgress();
  const soundOn = useSoundOn();
  const [open, setOpen] = useState(false);
  const [message, setMessage] = useState<string | null>(null);
  const fileInput = useRef<HTMLInputElement>(null);
  const { xp, coins, level, intoLevel, levelSize } = totals(progress);
  const needsAvatar = ready && progress.avatar === null;

  const exportSave = () => {
    const blob = new Blob([serializeProgress(progress)], { type: 'application/json' });
    const a = document.createElement('a');
    a.href = URL.createObjectURL(blob);
    a.download = `ferris-quest-${new Date().toISOString().slice(0, 10)}.json`;
    a.click();
    URL.revokeObjectURL(a.href);
  };

  const importSave = async (file: File | undefined) => {
    if (!file) return;
    try {
      const next = parseProgress(await file.text());
      if (!confirm(t('hud.importConfirm'))) return;
      setProgress(next);
      setMessage(t('hud.importOk'));
    } catch (e) {
      setMessage(`${t('hud.importBad')}: ${(e as Error).message}`);
    } finally {
      if (fileInput.current) fileInput.current.value = '';
    }
  };

  const reset = () => {
    if (confirm(t('hud.resetConfirm'))) setProgress(emptyProgress());
  };

  return (
    <div class="hud-stats">
      <button type="button" class="sign hud-player" onClick={() => setOpen(true)} aria-haspopup="dialog">
        {progress.avatar ? <Sprite name="avatar" avatar={progress.avatar} size={28} /> : <Sprite name="ferris" size={28} />}
        <span class="sr-only">{t('hud.menu')}</span>
      </button>
      <div class="sign hud-level" title={`${xp} XP`}>
        <span>
          {t('hud.level')} {level}
        </span>
        <progress max={levelSize} value={intoLevel} aria-label={`${intoLevel} / ${levelSize} XP`} />
      </div>
      <button type="button" class="sign hud-sound" aria-pressed={soundOn} onClick={() => setSoundOn(!soundOn)} title={t('hud.sound')}>
        <span aria-hidden="true">{soundOn ? '🔊' : '🔇'}</span>
        <span class="sr-only">{t('hud.sound')}</span>
      </button>
      <div class="sign hud-coins">
        <Sprite name="coin" size={18} />
        <span aria-label={t('hud.coins')}>{coins}</span>
      </div>

      <Dialog open={open} onClose={() => setOpen(false)} label={t('hud.menu')}>
        <h2>{t('hud.menu')}</h2>
        <AvatarPicker locale={locale} value={progress.avatar} onPick={(avatar) => setProgress({ ...progress, avatar })} />

        <h3>{t('hud.badges')}</h3>
        {progress.badges.length === 0 ? (
          <p>{t('hud.noBadges')}</p>
        ) : (
          <ul class="badges">
            {progress.badges.map((b) => (
              <li key={b}>
                <Sprite name="badge" size={28} />
                {badgeLabel(t, zoneNames, b)}
              </li>
            ))}
          </ul>
        )}

        <h3>{t('hud.save')}</h3>
        <p>{t('hud.saveHelp')}</p>
        {!storageOk && <p class="warn">{t('hud.storageOff')}</p>}
        <div class="row">
          <button type="button" class="sign" onClick={exportSave}>
            {t('hud.export')}
          </button>
          <label class="sign">
            {t('hud.import')}
            <input ref={fileInput} type="file" accept="application/json,.json" class="sr-only" onChange={(e) => importSave(e.currentTarget.files?.[0])} />
          </label>
          <button type="button" class="sign danger" onClick={reset}>
            {t('hud.reset')}
          </button>
        </div>
        {message && <p role="status">{message}</p>}
        <form method="dialog">
          <button class="sign">{t('hud.close')}</button>
        </form>
      </Dialog>

      {/* First visit: pick an avatar. Closing without choosing (Esc) gives the first one. */}
      <Dialog open={needsAvatar} onClose={() => progress.avatar ?? setProgress({ ...progress, avatar: 'sprout' })} label={t('avatar.pick')}>
        <FerrisSays name={t('ferris.name')}>{t('avatar.intro')}</FerrisSays>
        <AvatarPicker locale={locale} value={progress.avatar} onPick={(avatar) => setProgress({ ...progress, avatar })} />
      </Dialog>
    </div>
  );
}
