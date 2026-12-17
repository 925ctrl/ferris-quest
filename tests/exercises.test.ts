import assert from 'node:assert/strict';
import { test } from 'node:test';
import { checkFill, parseTestRun, shuffledOrder } from '../src/engine/exercises.ts';
import { testNames } from '../src/lib/exercises.ts';

// Real answers from play.rust-lang.org/execute with tests: true.
const failing = {
  success: false,
  stdout:
    '\nrunning 2 tests\ntest t::a ... ok\ntest t::b ... FAILED\n\nfailures:\n\n---- t::b stdout ----\nassertion `left == right` failed\n\ntest result: FAILED. 1 passed; 1 failed; 0 ignored\n',
  stderr:
    '   Compiling playground v0.0.1 (/playground)\n    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.49s\n     Running unittests src/lib.rs (target/debug/x)\nerror: test failed, to rerun pass `--lib`\n',
};

test('a test run reports each test by name, without cargo noise', () => {
  const r = parseTestRun(failing);
  assert.equal(r.kind, 'tests');
  if (r.kind !== 'tests') return;
  assert.deepEqual(r.results, { a: 'ok', b: 'failed' });
  assert.equal(r.passed, false);
  assert.doesNotMatch(r.log, /Compiling|to rerun/);
});

test('a run passes only when every test is ok', () => {
  const r = parseTestRun({ success: true, stdout: 'running 1 test\ntest tests::x ... ok\n', stderr: '' });
  assert.deepEqual(r, { kind: 'tests', results: { x: 'ok' }, passed: true, log: 'running 1 test\ntest tests::x ... ok' });
  // A run with no tests proves nothing.
  assert.equal((parseTestRun({ success: true, stdout: 'running 0 tests\n', stderr: '' }) as { passed: boolean }).passed, false);
});

test('a compile error is told apart from failing tests', () => {
  const r = parseTestRun({
    success: false,
    stdout: '',
    stderr: '   Compiling playground v0.0.1 (/playground)\nerror[E0423]: expected function, found macro `println`\n',
  });
  assert.deepEqual(r, { kind: 'compile-error', log: 'error[E0423]: expected function, found macro `println`' });
});

test('blanks ignore surrounding and repeated whitespace', () => {
  assert.deepEqual(checkFill(['fn', 'a + b'], [' fn ', 'a  +b']), [true, false]);
  assert.deepEqual(checkFill(['fn', 'a + b'], ['fn', ' a   + b']), [true, true]);
  assert.deepEqual(checkFill(['x'], []), [false]);
});

test('shuffles are stable per seed, complete, and never already solved', () => {
  for (const n of [2, 3, 4, 7]) {
    for (const seed of ['a', 'b', 'hello-order-main', 'x'.repeat(30)]) {
      const o = shuffledOrder(n, seed);
      assert.deepEqual([...o].sort((a, b) => a - b), Array.from({ length: n }, (_, i) => i));
      assert.notDeepEqual(o, Array.from({ length: n }, (_, i) => i), `${n} ${seed}`);
      assert.deepEqual(shuffledOrder(n, seed), o);
    }
  }
});

test('test names are read from tests.rs in order', () => {
  const src = '#[cfg(test)]\nmod tests {\n  #[test]\n  fn one() {}\n  #[test]\n  #[should_panic]\n  fn two() {}\n  fn helper() {}\n}';
  assert.deepEqual(testNames(src), ['one', 'two']);
});
