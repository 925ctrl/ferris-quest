import { avatars, type AvatarId } from '../engine/sprites.ts';
import { useTranslations, type Locale } from '../i18n/ui.ts';
import { Sprite } from './Sprite.tsx';

export function AvatarPicker({ locale, value, onPick }: { locale: Locale; value: AvatarId | null; onPick: (id: AvatarId) => void }) {
  const t = useTranslations(locale);
  return (
    <fieldset class="avatar-picker">
      <legend class="pixel">{t('avatar.pick')}</legend>
      {(Object.keys(avatars) as AvatarId[]).map((id) => (
        <label key={id} class={id === value ? 'chosen' : undefined}>
          <input type="radio" name="avatar" value={id} checked={id === value} onChange={() => onPick(id)} />
          <Sprite name="avatar" avatar={id} size={48} />
          <span>{t(`avatar.${id}`)}</span>
        </label>
      ))}
    </fieldset>
  );
}
