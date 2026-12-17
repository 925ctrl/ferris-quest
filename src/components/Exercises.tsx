import type { ComponentChildren } from 'preact';
import { useState } from 'preact/hooks';
import {
  checkFill, parseTestRun, playgroundRequest, PLAYGROUND_URL, shuffledOrder, type ExerciseView, type TestRun,
} from '../engine/exercises.ts';
import { useTranslations } from '../i18n/ui.ts';
import { CodeEditor } from './CodeEditor.tsx';
import { play } from './sound.ts';
import { Sprite } from './Sprite.tsx';

type T = ReturnType<typeof useTranslations>;
type CardProps<K extends ExerciseView['kind']> = { ex: Extract<ExerciseView, { kind: K }>; t: T; onSolve: () => void };

/** Exercise texts may mark code with `backticks`; nothing else is interpreted. */
export function Inline({ text }: { text: string }) {
  return <>{text.split('`').map((part, i) => (i % 2 ? <code key={i}>{part}</code> : part))}</>;
}

/** One exercise card. `solved` comes from saved progress, so a finished card stays finished. */
export function Exercise({ ex, n, solved, t, onSolve }: { ex: ExerciseView; n: number; solved: boolean; t: T; onSolve: () => void }) {
  return (
    <section class={`exercise ${solved ? 'solved' : ''}`} aria-labelledby={`${ex.id}-title`}>
      <h3 id={`${ex.id}-title`} class="pixel">
        {t('ex.challenge', { n })} · {t(`ex.kind.${ex.kind}`)}
        {solved && (
          <span class="solved-mark">
            <Sprite name="star" size={18} /> {t('ex.solved')}
          </span>
        )}
      </h3>
      <p>
        <Inline text={ex.prompt} />
      </p>
      {ex.kind === 'code' && <CodeCard ex={ex} t={t} onSolve={onSolve} />}
      {ex.kind === 'quiz' && <QuizCard ex={ex} t={t} onSolve={onSolve} />}
      {ex.kind === 'fill' && <FillCard ex={ex} t={t} onSolve={onSolve} />}
      {ex.kind === 'order' && <OrderCard ex={ex} t={t} onSolve={onSolve} />}
    </section>
  );
}

// ---------- shared pieces ----------

/** Hints come one at a time; the solution (when there is one) unlocks after the last hint. */
function Help({ hints, solution, t }: { hints: string[]; solution?: ComponentChildren; t: T }) {
  const [shown, setShown] = useState(0);
  const [showSolution, setShowSolution] = useState(false);
  const canShowSolution = solution !== undefined && shown >= hints.length;
  return (
    <div class="help">
      {hints.slice(0, shown).map((h, i) => (
        <p key={i} class="hint">
          <Sprite name="ferris" size={24} />
          <span>
            <strong>{t('ex.hintN', { n: i + 1 })}:</strong> <Inline text={h} />
          </span>
        </p>
      ))}
      {showSolution && <div class="solution">{solution}</div>}
      <div class="row">
        {shown < hints.length && (
          <button type="button" class="sign small" onClick={() => setShown(shown + 1)}>
            {t('ex.hint')} ({shown + 1}/{hints.length})
          </button>
        )}
        {canShowSolution && !showSolution && (
          <button type="button" class="sign small" onClick={() => setShowSolution(true)}>
            {t('ex.showSolution')}
          </button>
        )}
      </div>
    </div>
  );
}

/** Announced to screen readers as it changes. */
function Feedback({ ok, children }: { ok: boolean | null; children?: ComponentChildren }) {
  return (
    <div class={`feedback ${ok === true ? 'ok' : ok === false ? 'bad' : ''}`} role="status">
      {children}
    </div>
  );
}

// ---------- quiz ----------

function QuizCard({ ex, t, onSolve }: CardProps<'quiz'>) {
  const [picked, setPicked] = useState<number | null>(null);
  const [checked, setChecked] = useState<number | null>(null);
  const right = checked !== null && checked === ex.answer;
  const check = (e: Event) => {
    e.preventDefault();
    if (picked === null) return;
    setChecked(picked);
    if (picked === ex.answer) onSolve();
    else play('wrong');
  };
  return (
    <form onSubmit={check}>
      <fieldset class="quiz" disabled={right}>
        <legend class="sr-only">{ex.prompt}</legend>
        {ex.options.map((o, i) => (
          <label key={i} class={picked === i ? 'chosen' : ''}>
            <input type="radio" name={ex.id} checked={picked === i} onChange={() => setPicked(i)} /> <Inline text={o} />
          </label>
        ))}
      </fieldset>
      {!right && (
        <button type="submit" class="sign" disabled={picked === null}>
          {t('ex.check')}
        </button>
      )}
      <Feedback ok={checked === null ? null : right}>
        {checked !== null && (right ? t('ex.right') : t('ex.wrong'))}
        {right && ex.explain && (
          <>
            {' '}
            <Inline text={ex.explain} />
          </>
        )}
      </Feedback>
      {!right && <Help hints={ex.hints} t={t} />}
    </form>
  );
}

// ---------- fill in the blanks ----------

function FillCard({ ex, t, onSolve }: CardProps<'fill'>) {
  const [given, setGiven] = useState(() => ex.answers.map(() => ''));
  const [marks, setMarks] = useState<boolean[] | null>(null);
  const right = marks !== null && marks.every(Boolean);
  const check = (e: Event) => {
    e.preventDefault();
    const m = checkFill(ex.answers, given);
    setMarks(m);
    if (m.every(Boolean)) onSolve();
    else play('wrong');
  };
  return (
    <form onSubmit={check}>
      <pre class="fill">
        {ex.parts.map((part, i) => (
          <>
            {part}
            {i < ex.answers.length && (
              <input
                class={marks ? (marks[i] ? 'ok' : 'bad') : ''}
                aria-label={t('ex.blankN', { n: i + 1 })}
                aria-invalid={marks ? !marks[i] : undefined}
                size={Math.max(ex.answers[i].length, 3)}
                value={given[i]}
                readOnly={right}
                autocomplete="off"
                autocapitalize="off"
                spellcheck={false}
                onInput={(e) => setGiven(given.map((g, j) => (j === i ? (e.currentTarget as HTMLInputElement).value : g)))}
              />
            )}
          </>
        ))}
      </pre>
      {!right && (
        <button type="submit" class="sign">
          {t('ex.check')}
        </button>
      )}
      <Feedback ok={marks === null ? null : right}>
        {marks !== null && (right ? t('ex.right') : t('ex.blanksWrong', { n: marks.filter((m) => !m).length }))}
      </Feedback>
      {!right && <Help hints={ex.hints} solution={<pre>{ex.solution}</pre>} t={t} />}
    </form>
  );
}

// ---------- put the lines in order ----------

function OrderCard({ ex, t, onSolve }: CardProps<'order'>) {
  const [order, setOrder] = useState(() => shuffledOrder(ex.lines.length, ex.id));
  const [checked, setChecked] = useState<boolean | null>(null);
  const [moved, setMoved] = useState('');
  const right = checked === true;
  const move = (from: number, to: number) => {
    const next = [...order];
    [next[from], next[to]] = [next[to], next[from]];
    setOrder(next);
    setChecked(null);
    setMoved(t('ex.moved', { line: ex.lines[order[from]].trim(), n: to + 1 }));
  };
  const check = () => {
    // Compare text, not positions: two identical lines may swap places.
    const ok = order.map((i) => ex.lines[i]).join('\n') === ex.solution;
    setChecked(ok);
    if (ok) onSolve();
    else play('wrong');
  };
  return (
    <div>
      <ol class="order-list">
        {order.map((line, pos) => (
          <li key={line}>
            <code>{ex.lines[line]}</code>
            {!right && (
              <span class="order-buttons">
                <button type="button" class="sign small" disabled={pos === 0} onClick={() => move(pos, pos - 1)} aria-label={t('ex.up', { n: pos + 1 })}>
                  ↑
                </button>
                <button
                  type="button"
                  class="sign small"
                  disabled={pos === order.length - 1}
                  onClick={() => move(pos, pos + 1)}
                  aria-label={t('ex.down', { n: pos + 1 })}
                >
                  ↓
                </button>
              </span>
            )}
          </li>
        ))}
      </ol>
      <p class="sr-only" aria-live="polite">
        {moved}
      </p>
      {!right && (
        <button type="button" class="sign" onClick={check}>
          {t('ex.check')}
        </button>
      )}
      <Feedback ok={checked}>{checked !== null && (right ? t('ex.right') : t('ex.orderWrong'))}</Feedback>
      {!right && <Help hints={ex.hints} solution={<pre>{ex.solution}</pre>} t={t} />}
    </div>
  );
}

// ---------- real code, run in the Rust Playground ----------

const RUN_TIMEOUT_MS = 30_000;

type RunState = { kind: 'idle' } | { kind: 'running' } | { kind: 'error'; message: string } | TestRun;

async function runInPlayground(code: string, t: T): Promise<RunState> {
  try {
    const res = await fetch(PLAYGROUND_URL, {
      method: 'POST',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify(playgroundRequest(code)),
      signal: AbortSignal.timeout(RUN_TIMEOUT_MS),
    });
    if (res.status === 429) return { kind: 'error', message: t('ex.busy') };
    if (!res.ok) return { kind: 'error', message: t('ex.playgroundDown', { status: res.status }) };
    const body = (await res.json()) as { success?: unknown; stdout?: unknown; stderr?: unknown; error?: unknown };
    if (typeof body.stdout !== 'string' || typeof body.stderr !== 'string') {
      return { kind: 'error', message: t('ex.playgroundDown', { status: typeof body.error === 'string' ? body.error : res.status }) };
    }
    return parseTestRun({ success: body.success === true, stdout: body.stdout, stderr: body.stderr });
  } catch (e) {
    return { kind: 'error', message: (e as Error).name === 'TimeoutError' ? t('ex.timeout') : t('ex.offline') };
  }
}

function CodeCard({ ex, t, onSolve }: CardProps<'code'>) {
  const [code, setCode] = useState(ex.starter);
  const [run, setRun] = useState<RunState>({ kind: 'idle' });
  const passed = run.kind === 'tests' && run.passed;

  const execute = async () => {
    if (run.kind === 'running') return;
    setRun({ kind: 'running' });
    const result = await runInPlayground(`${code}\n${ex.tests}`, t);
    setRun(result);
    if (result.kind === 'tests' && result.passed) onSolve();
    else if (result.kind !== 'error') play('wrong'); // a Playground outage is not the player's mistake
  };

  const results = run.kind === 'tests' ? run.results : {};
  return (
    <div>
      <h4 class="pixel">{t('ex.goals')}</h4>
      <ul class="goals">
        {ex.goals.map((g) => {
          const status = results[g.test];
          return (
            <li key={g.test} class={status ?? ''}>
              <span aria-hidden="true">{status === 'ok' ? '✔' : status === 'failed' ? '✘' : '○'}</span>
              <span>
                <Inline text={g.text} />
                {status && <span class="sr-only"> · {status === 'ok' ? t('ex.goalOk') : t('ex.goalFailed')}</span>}
              </span>
            </li>
          );
        })}
      </ul>
      <CodeEditor value={code} onChange={setCode} onRun={execute} label={t('ex.editor')} help={t('ex.editorHelp')} />
      <div class="row">
        <button type="button" class="sign" onClick={execute} disabled={run.kind === 'running'}>
          {run.kind === 'running' ? t('ex.running') : `▶ ${t('ex.run')}`}
        </button>
        <button type="button" class="sign small" onClick={() => (setCode(ex.starter), setRun({ kind: 'idle' }))}>
          {t('ex.reset')}
        </button>
      </div>
      <Feedback ok={run.kind === 'tests' ? passed : run.kind === 'idle' || run.kind === 'running' ? null : false}>
        {run.kind === 'error' && run.message}
        {run.kind === 'compile-error' && t('ex.compileError')}
        {run.kind === 'tests' &&
          (passed
            ? t('ex.allPassed')
            : t('ex.someFailed', { n: Object.values(run.results).filter((s) => s !== 'ok').length, total: ex.goals.length }))}
      </Feedback>
      {(run.kind === 'compile-error' || (run.kind === 'tests' && !passed)) && (
        <details class="run-log" open={run.kind === 'compile-error'}>
          <summary>{t('ex.output')}</summary>
          <pre>{run.log}</pre>
        </details>
      )}
      {!passed && <Help hints={ex.hints} solution={<SolutionCode code={ex.solution} t={t} onUse={setCode} />} t={t} />}
      <p class="credit">{t('ex.poweredBy')}</p>
    </div>
  );
}

function SolutionCode({ code, t, onUse }: { code: string; t: T; onUse: (code: string) => void }) {
  return (
    <>
      <pre>{code}</pre>
      <button type="button" class="sign small" onClick={() => onUse(code)}>
        {t('ex.useSolution')}
      </button>
    </>
  );
}
