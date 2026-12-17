import type { ComponentChildren } from 'preact';
import { useEffect, useRef } from 'preact/hooks';

/** Native modal <dialog>: focus trap, Esc to close and inert background come from the browser. */
export function Dialog({ open, onClose, label, children }: { open: boolean; onClose: () => void; label: string; children: ComponentChildren }) {
  const ref = useRef<HTMLDialogElement>(null);
  useEffect(() => {
    const d = ref.current;
    if (!d) return;
    if (open && !d.open) d.showModal();
    if (!open && d.open) d.close();
  }, [open]);
  return (
    <dialog ref={ref} class="parchment dialog" aria-label={label} onClose={onClose}>
      {open && children}
    </dialog>
  );
}
