// 8-bit sound effects synthesized with Web Audio: no audio files to download.
// Silent unless the player turned sound on (store.ts keeps that choice). The AudioContext is
// created on the first effect, which always follows a click, so browsers allow it to play.
import { getSoundOn } from './store.ts';

export type Sfx = 'right' | 'wrong' | 'quest' | 'levelUp';

/** Notes as [frequency Hz, start s, length s]. */
const TUNES: Record<Sfx, [number, number, number][]> = {
  right: [[784, 0, 0.08], [1047, 0.08, 0.12]],
  wrong: [[220, 0, 0.12], [175, 0.12, 0.18]],
  quest: [[523, 0, 0.1], [659, 0.1, 0.1], [784, 0.2, 0.1], [1047, 0.3, 0.25]],
  levelUp: [[523, 0, 0.08], [784, 0.08, 0.08], [1047, 0.16, 0.08], [1319, 0.24, 0.08], [1568, 0.32, 0.3]],
};

let ctx: AudioContext | null = null;

export function play(sfx: Sfx) {
  if (!getSoundOn() || typeof AudioContext === 'undefined') return;
  try {
    ctx ??= new AudioContext();
    if (ctx.state === 'suspended') void ctx.resume();
    const t0 = ctx.currentTime;
    for (const [freq, start, length] of TUNES[sfx]) {
      const osc = ctx.createOscillator();
      const gain = ctx.createGain();
      osc.type = 'square';
      osc.frequency.value = freq;
      // Quiet, with a short fade so notes do not click.
      gain.gain.setValueAtTime(0.06, t0 + start);
      gain.gain.exponentialRampToValueAtTime(0.0001, t0 + start + length);
      osc.connect(gain).connect(ctx.destination);
      osc.start(t0 + start);
      osc.stop(t0 + start + length);
    }
  } catch {
    // No audio is never an error worth showing.
  }
}
