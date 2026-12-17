import type { EditorView } from '@codemirror/view';
import { useEffect, useId, useRef, useState } from 'preact/hooks';

type Props = { value: string; onChange: (code: string) => void; onRun: () => void; label: string; help: string };

/**
 * CodeMirror 6 with Rust highlighting. It is loaded only when an editor is on screen,
 * so lessons without code exercises stay light. Until then the code shows as plain text.
 * Tab indents; Esc then Tab leaves the editor (CodeMirror's own keyboard escape hatch).
 */
export function CodeEditor({ value, onChange, onRun, label, help }: Props) {
  const host = useRef<HTMLDivElement>(null);
  const view = useRef<EditorView | null>(null);
  const latest = useRef({ onChange, onRun });
  latest.current = { onChange, onRun };
  const [loaded, setLoaded] = useState(false);
  const id = useId();

  useEffect(() => {
    let cancelled = false;
    (async () => {
      const [{ basicSetup }, { EditorView, keymap }, { indentWithTab }, { rust }, { oneDark }] = await Promise.all([
        import('codemirror'),
        import('@codemirror/view'),
        import('@codemirror/commands'),
        import('@codemirror/lang-rust'),
        import('@codemirror/theme-one-dark'),
      ]);
      if (cancelled || !host.current) return;
      view.current = new EditorView({
        doc: value,
        parent: host.current,
        extensions: [
          keymap.of([{ key: 'Mod-Enter', run: () => (latest.current.onRun(), true) }, indentWithTab]),
          basicSetup,
          rust(),
          oneDark,
          EditorView.contentAttributes.of({ 'aria-label': label, 'aria-describedby': `${id}-help` }),
          EditorView.updateListener.of((u) => u.docChanged && latest.current.onChange(u.state.doc.toString())),
        ],
      });
      setLoaded(true);
    })();
    return () => {
      cancelled = true;
      view.current?.destroy();
      view.current = null;
    };
  }, []);

  // Outside changes (reset, show solution) replace the editor's text.
  useEffect(() => {
    const v = view.current;
    if (v && v.state.doc.toString() !== value) v.dispatch({ changes: { from: 0, to: v.state.doc.length, insert: value } });
  }, [value]);

  return (
    <div class="code-editor">
      <div ref={host} />
      {!loaded && <pre aria-label={label}>{value}</pre>}
      <p id={`${id}-help`} class="editor-help">
        {help}
      </p>
    </div>
  );
}
