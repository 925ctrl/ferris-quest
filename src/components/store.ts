// The one place that touches localStorage. Every island on a page imports this module,
// so they share one in-memory copy and re-render together; other tabs sync via `storage` events.
import { useEffect, useState } from 'preact/hooks';
import { emptyProgress, parseProgress, serializeProgress, type Progress } from '../engine/progress.ts';

const KEY = 'ferris-quest:progress';

let current: Progress = emptyProgress();
let loaded = false;
let storageOk = true;
const listeners = new Set<() => void>();

function notify() {
  for (const l of listeners) l();
}

function load() {
  if (loaded || typeof window === 'undefined') return;
  loaded = true;
  try {
    const text = localStorage.getItem(KEY);
    if (text !== null) current = parseProgress(text);
  } catch (e) {
    // A corrupt save must not brick the site, but it must not be silently overwritten either:
    // keep a copy next to it so it can be recovered by hand.
    try {
      const text = localStorage.getItem(KEY);
      if (text !== null) localStorage.setItem(`${KEY}:corrupt`, text);
    } catch {
      storageOk = false;
    }
    console.warn('Ferris Quest: ignoring unreadable progress', e);
  }
  window.addEventListener('storage', (ev) => {
    if (ev.key !== KEY) return;
    try {
      current = ev.newValue === null ? emptyProgress() : parseProgress(ev.newValue);
      notify();
    } catch {
      // another tab wrote something we cannot read; keep ours
    }
  });
}

/** The latest progress, including changes made since this component last rendered. */
export function getProgress(): Progress {
  load();
  return current;
}

export function setProgress(next: Progress) {
  current = next;
  try {
    localStorage.setItem(KEY, serializeProgress(next));
    storageOk = true;
  } catch {
    storageOk = false; // private mode or quota: keep playing in memory
  }
  notify();
}

/** Current progress plus whether it came from the browser yet (false during SSR and the first paint). */
export function useProgress(): { progress: Progress; ready: boolean; storageOk: boolean } {
  const [, force] = useState(0);
  const [ready, setReady] = useState(false);
  useEffect(() => {
    load();
    const l = () => force((n) => n + 1);
    listeners.add(l);
    setReady(true);
    return () => void listeners.delete(l);
  }, []);
  return { progress: ready ? current : emptyProgress(), ready, storageOk };
}

// ---------- sound preference ----------
// A setting of this device, not progress: it lives under its own key and is not part of save files.
// Off by default; only the value 'on' turns it on.

const SOUND_KEY = 'ferris-quest:sound';
let soundOn: boolean | null = null;
const soundListeners = new Set<() => void>();

export function getSoundOn(): boolean {
  if (soundOn === null) {
    try {
      soundOn = localStorage.getItem(SOUND_KEY) === 'on';
    } catch {
      soundOn = false;
    }
  }
  return soundOn;
}

export function setSoundOn(on: boolean) {
  soundOn = on;
  try {
    localStorage.setItem(SOUND_KEY, on ? 'on' : 'off');
  } catch {
    // keep the choice for this visit only
  }
  for (const l of soundListeners) l();
}

/** The sound setting; false during SSR and the first paint, like progress. */
export function useSoundOn(): boolean {
  const [, force] = useState(0);
  const [ready, setReady] = useState(false);
  useEffect(() => {
    const l = () => force((n) => n + 1);
    soundListeners.add(l);
    setReady(true);
    return () => void soundListeners.delete(l);
  }, []);
  return ready && getSoundOn();
}
