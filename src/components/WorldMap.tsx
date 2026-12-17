import { zoneStates, nextQuest, type ZoneState } from '../engine/progress.ts';
import { sprites, type AvatarId, type SpriteName } from '../engine/sprites.ts';
import { useTranslations, type Locale } from '../i18n/ui.ts';
import type { ZoneView } from '../lib/world.ts';
import { FerrisSays } from './Ferris.tsx';
import { Sprite } from './Sprite.tsx';
import { useProgress } from './store.ts';

const W = 24;
const H = 16;
const TILE = 16; // sprite pixels per map tile, so sprites map 1:1 onto tiles

// Fixed scenery so every visit looks the same (and SSR matches hydration).
const TREES: [number, number][] = [
  [0, 0], [1, 1], [7, 0], [8, 1], [13, 0], [21, 0], [22, 1], [23, 4], [0, 9], [1, 5],
  [7, 5], [13, 5], [17, 6], [23, 10], [0, 14], [8, 15], [12, 15], [17, 15], [23, 15], [22, 14],
];
// A river crossing the map between the lower and upper rows of zones.
const RIVER = 'M0 10.5 C4 9.5 7 11 11 10 S17 10.6 20 10.2 S23 10.5 24 10';

/** A sprite placed on the map grid: 16 sprite pixels = 1 tile. */
function SpriteAt({ name, x, y, avatar, scale = 1 }: { name: SpriteName; x: number; y: number; avatar?: AvatarId; scale?: number }) {
  return <Sprite name={name} x={x} y={y} avatar={avatar} size={((sprites[name] as readonly string[])[0].length / TILE) * scale} />;
}

export function WorldMap({ locale, zones }: { locale: Locale; zones: ZoneView[] }) {
  const t = useTranslations(locale);
  const { progress, ready } = useProgress();
  const states = zoneStates(progress, zones);
  const current = zones.find((z) => states.get(z.number) === 'current');
  const next = current ? nextQuest(progress, current.quests) : null;
  const label: Record<ZoneState, string> = {
    done: t('zone.done'),
    current: t('zone.current'),
    fog: t('zone.fog'),
    soon: t('zone.soon'),
  };
  const path = zones.map((z, i) => `${i ? 'L' : 'M'}${z.map.x + 0.5} ${z.map.y + 0.5}`).join(' ');

  return (
    <div class="world">
      {ready && (
        <FerrisSays name={t('ferris.name')}>
          {Object.keys(progress.quests).length === 0
            ? t('ferris.welcome')
            : next
              ? t('ferris.next', { quest: next.title })
              : t('ferris.allDone')}
        </FerrisSays>
      )}

      <svg class="map" viewBox={`0 0 ${W} ${H}`} role="group" aria-label={t('world.title')}>
        <defs>
          <pattern id="grass" width="2" height="2" patternUnits="userSpaceOnUse">
            <rect width="2" height="2" fill="#5fae3d" />
            <rect width="1" height="1" fill="#57a337" />
            <rect x="1" y="1" width="1" height="1" fill="#57a337" />
          </pattern>
        </defs>
        <rect width={W} height={H} fill="url(#grass)" />
        <path d={RIVER} stroke="#23609c" stroke-width="1.3" fill="none" />
        <path d={RIVER} stroke="#3b8fd9" stroke-width="0.9" fill="none" />
        <path d={path} stroke="#6e3f1f" stroke-width="0.7" fill="none" stroke-linejoin="round" />
        <path d={path} stroke="#d9b27c" stroke-width="0.45" fill="none" stroke-linejoin="round" stroke-dasharray="0.6 0.25" />
        {TREES.map(([x, y]) => (
          <SpriteAt key={`${x}-${y}`} name="tree" x={x} y={y} />
        ))}

        {zones.map((z) => {
          const state = states.get(z.number) ?? 'soon';
          const cx = z.map.x + 0.5;
          const cy = z.map.y + 0.5;
          const text = `${z.number}. ${z.name}`;
          const w = text.length * 0.2 + 0.5;
          // Neighbouring zones sit close together: alternate labels below/above so they never overlap.
          const ly = z.number % 2 ? cy + 1.15 : cy - 1.95;
          return (
            <a key={z.id} href={z.href} class={`zone-pin ${state}`} aria-label={`${text}. ${label[state]}`}>
              <circle cx={cx} cy={cy} r="1.25" class="halo" />
              <SpriteAt name={z.sprite} x={cx - 1} y={cy - 1} scale={2} />
              {(state === 'fog' || state === 'soon') && <circle cx={cx} cy={cy} r="1.1" class="fog" />}
              <g class="zone-label">
                <rect x={cx - w / 2} y={ly} width={w} height="0.8" rx="0.1" />
                <text x={cx} y={ly + 0.58} text-anchor="middle">
                  {text}
                </text>
              </g>
              {state === 'done' && <SpriteAt name="star" x={cx + 0.5} y={cy - 1.3} scale={1.4} />}
            </a>
          );
        })}

        {ready && progress.avatar && current && (
          <g class="player">
            <SpriteAt name="avatar" avatar={progress.avatar} x={current.map.x - 1.1} y={current.map.y} scale={1.3} />
          </g>
        )}
      </svg>

      {/* The same map as a list: for screen readers, small screens and anyone who prefers text. */}
      <ol class="zone-list">
        {zones.map((z) => {
          const state = states.get(z.number) ?? 'soon';
          const done = z.quests.filter((q) => progress.quests[q.slug]).length;
          return (
            <li key={z.id} class={state}>
              <a href={z.href} class="parchment zone-card">
                <Sprite name={z.sprite} size={40} />
                <span>
                  <strong class="pixel">
                    {z.number}. {z.name}
                  </strong>
                  <small>{z.blurb}</small>
                  <small class="state">
                    {label[state]}
                    {z.quests.length > 0 && ` · ${done}/${z.quests.length} ${t('zone.quests')}`}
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
