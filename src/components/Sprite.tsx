import { palette, sprites, avatars, type AvatarId, type SpriteName } from '../engine/sprites.ts';

type Props = {
  name: SpriteName;
  /** Width in CSS px, or in user units when nested inside another <svg> (with x and y). */
  size?: number;
  x?: number;
  y?: number;
  avatar?: AvatarId;
  class?: string;
  title?: string;
};

/** Pixel art as SVG: each horizontal run of one color is one rect, so it stays sharp at any size. */
export function Sprite({ name, size = 48, x: left, y: top, avatar, class: className, title }: Props) {
  const rows = sprites[name] as readonly string[];
  const colors: Record<string, string> = avatar ? { ...palette, ...avatars[avatar] } : palette;
  const width = rows[0].length;
  const rects = [];
  for (let y = 0; y < rows.length; y++) {
    const row = rows[y];
    for (let x = 0; x < width; ) {
      const ch = row[x];
      let end = x + 1;
      while (end < width && row[end] === ch) end++;
      const fill = colors[ch];
      if (ch !== '.' && fill) rects.push(<rect key={`${x}-${y}`} x={x} y={y} width={end - x} height={1} fill={fill} />);
      x = end;
    }
  }
  return (
    <svg
      class={className}
      x={left}
      y={top}
      viewBox={`0 0 ${width} ${rows.length}`}
      width={size}
      height={(size * rows.length) / width}
      shape-rendering="crispEdges"
      role={title ? 'img' : undefined}
      aria-hidden={title ? undefined : true}
      aria-label={title}
    >
      {rects}
    </svg>
  );
}
