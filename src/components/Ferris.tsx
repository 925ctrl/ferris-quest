import type { ComponentChildren } from 'preact';
import { Sprite } from './Sprite.tsx';

/** Ferris, the NPC guide, speaking in a dialog box. */
export function FerrisSays({ name, children }: { name: string; children: ComponentChildren }) {
  return (
    <div class="ferris-says" role="status">
      <Sprite name="ferris" size={56} />
      <div class="bubble">
        <strong class="pixel">{name}</strong>
        <p>{children}</p>
      </div>
    </div>
  );
}
