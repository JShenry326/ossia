import assert from 'node:assert/strict';

import { test } from 'vite-plus/test';

import { routeMini } from '../../../scripts/ci/mini.mjs';

const env = {
  GITHUB_RUN_ID: '8',
  GITHUB_RUN_ATTEMPT: '2',
  GITHUB_SHA: 'a'.repeat(40),
  GITHUB_EVENT_NAME: 'push',
  GITHUB_REF: 'refs/heads/main',
  GITHUB_REPOSITORY: 'micooz/ossia',
  MINI_MODE: 'prefer',
  MINI_REVISION: 'b'.repeat(40),
  MINI_TOKEN: 'test',
};
const runner = {
  id: 3,
  name: 'ossia-m6',
  busy: false,
  status: 'online',
  labels: ['self-hosted', 'macOS', 'ARM64', 'ossia-m6'].map((name) => ({ name })),
};
const child = {
  id: 4,
  run_attempt: 1,
  head_sha: env.MINI_REVISION,
  event: 'workflow_dispatch',
  display_title: 'Ossia 8.2 ' + env.GITHUB_SHA,
  path: '.github/workflows/check.yml',
  status: 'completed',
  conclusion: 'success',
};
const queuedRun = { ...child, status: 'queued', conclusion: null };
const job = {
  name: 'mac',
  runner_id: 3,
  status: 'in_progress',
  conclusion: 'success',
  steps: [
    'Preflight',
    'Validate source',
    'Download source',
    'Fetch trusted main',
    'Check macOS',
  ].map((name) => ({
    name,
    conclusion: 'success',
  })),
};

async function simulate({
  overrides = {},
  run = child,
  jobs = [job],
  machine = () => runner,
  broken,
  cancelDelay = 0,
} = {}) {
  let clock = 0;
  const calls = [];
  let id = 3;
  let cancelledAt;
  const dispatches = [];
  async function api(path, body) {
    calls.push(path);
    if (broken === path) throw new Error('unavailable');
    switch (path) {
      case '/runners':
        return { runners: [machine(calls.length)] };
      case '/workflows/check.yml/dispatches':
        dispatches.push(body);
        cancelledAt = undefined;
        return { workflow_run_id: ++id };
      case '/runs/' + id: {
        const state = typeof run === 'function' ? run(clock, id) : run;
        if (cancelledAt !== undefined && clock - cancelledAt >= cancelDelay)
          return { ...state, id, status: 'completed', conclusion: 'cancelled' };
        return { ...state, id };
      }
      case '/runs/' + id + '/jobs':
        return { jobs: typeof jobs === 'function' ? jobs(clock, id) : jobs };
      case '/runs/' + id + '/cancel':
        cancelledAt = clock;
        return;
      default:
        throw Error('unexpected request');
    }
  }
  const result = await routeMini(
    { ...env, ...overrides },
    api,
    () => clock,
    async (ms) => {
      clock += ms;
    },
  );
  return { ...result, clock, calls, dispatches };
}

test('untrusted events and disabled routes never contact the private repository', async () => {
  for (const overrides of [
    { GITHUB_EVENT_NAME: 'pull_request' },
    { GITHUB_REF: 'refs/heads/feature' },
    { GITHUB_REPOSITORY: 'fork/ossia' },
    { MINI_MODE: 'off' },
    { MINI_TOKEN: '' },
    { MINI_REVISION: '' },
  ]) {
    assert.deepEqual((await simulate({ overrides })).calls, []);
  }
});
test('busy, offline and mismatched workers immediately use hosted macOS', async () => {
  for (const change of [{ busy: true }, { status: 'offline' }, { labels: [] }, { name: 'other' }]) {
    const result = await simulate({ machine: () => ({ ...runner, ...change }) });
    assert.equal(result.route, 'hosted');
    assert.deepEqual(result.calls, ['/runners']);
  }
});
test('shadow dispatch does not wait for, cancel or accept the child result', async () => {
  const result = await simulate({ overrides: { MINI_MODE: 'shadow' } });
  assert.equal(result.route, 'hosted');
  assert.deepEqual(result.calls, ['/runners', '/workflows/check.yml/dispatches']);
});
test('prefer requires the exact private revision, request, worker and successful checks', async () => {
  const normal = await simulate();
  assert.equal(normal.route, 'passed');
  assert.deepEqual(normal.dispatches, [
    {
      ref: 'main',
      inputs: { parent: '8', attempt: '2', sha: env.GITHUB_SHA, expires: '165' },
    },
  ]);
  for (const run of [
    { ...child, head_sha: env.GITHUB_SHA },
    { ...child, run_attempt: 2 },
    { ...child, display_title: 'stale' },
    { ...child, conclusion: 'cancelled' },
  ]) {
    assert.equal((await simulate({ run })).route, 'failed');
  }
  for (const jobs of [
    [],
    [{ ...job, steps: [] }],
    [{ ...job, runner_id: 5 }],
    [{ ...job, conclusion: 'skipped' }],
  ]) {
    assert.equal((await simulate({ jobs })).route, 'failed');
  }
});
test('only an infrastructure failure can select the backup after a failed step', async () => {
  for (const name of [
    'Preflight',
    'Validate source',
    'Download source',
    'Fetch trusted main',
    'Check macOS',
  ]) {
    const result = await simulate({
      run: { ...child, conclusion: 'failure' },
      jobs: [{ ...job, conclusion: 'failure', steps: [{ name, conclusion: 'failure' }] }],
    });
    assert.equal(result.dispatches.length, ['Preflight', 'Download source'].includes(name) ? 2 : 1);
    assert.equal(
      result.route,
      ['Preflight', 'Download source'].includes(name) ? 'hosted' : 'failed',
    );
  }
});
test('cancel precisely the dispatched child on queue, disconnect or runtime timeout', async () => {
  const run = { ...child, status: 'in_progress', conclusion: null };
  for (const [options, expected] of [
    [{ machine: (n) => (n === 1 ? runner : { ...runner, status: 'offline' }) }, 90000],
    [{}, 1500000],
  ]) {
    const result = await simulate({ run, ...options });
    assert.equal(result.route, 'hosted');
    assert.equal(result.clock, expected);
    assert.equal(result.calls.at(-1), '/runs/4/cancel');
  }
});
test('the hosted path remains available on API errors', async () => {
  for (const broken of ['/runners', '/workflows/check.yml/dispatches', '/runs/4', '/runs/4/jobs']) {
    assert.equal((await simulate({ broken })).route, 'hosted');
  }
});

test('a matching active runner with delayed step logs has already accepted the job', async () => {
  const result = await simulate({
    run: { ...child, status: 'in_progress', conclusion: null },
    jobs: [{ ...job, conclusion: null, steps: [] }],
    machine: (n) => (n === 1 ? runner : { ...runner, status: 'offline' }),
  });
  assert.equal(result.reason, 'offline');
  assert.equal(result.clock, 90000);
});

test('only the main diagnostics workflow can request a source-free probe while disabled', async () => {
  const overrides = { GITHUB_EVENT_NAME: 'workflow_dispatch', MINI_MODE: 'off' };
  assert.deepEqual((await simulate({ overrides })).calls, []);
  overrides.GITHUB_WORKFLOW_REF =
    'micooz/ossia/.github/workflows/mini-controller.yml@refs/heads/main';
  const run = { ...child, display_title: 'Ossia smoke.8 ' + env.GITHUB_SHA };
  const probe = {
    ...job,
    steps: job.steps.map((step, index) => (index < 2 ? step : { ...step, conclusion: 'skipped' })),
  };
  const result = await simulate({ overrides, run, jobs: [probe] });
  assert.equal(result.route, 'passed');
  assert.deepEqual(result.dispatches[0].inputs, {
    parent: 'smoke',
    attempt: '8',
    sha: env.GITHUB_SHA,
    expires: '165',
  });
  assert.equal((await simulate({ overrides, run })).route, 'failed');
  assert.equal((await simulate({ jobs: [probe] })).route, 'failed');
});

test('a queued dispatch may briefly show the workflow name but must resolve to the exact title', async () => {
  const queued = { ...child, status: 'queued', conclusion: null, display_title: 'Mac mini' };
  const result = await simulate({ run: (clock) => (clock < 2000 ? queued : child) });
  assert.equal(result.route, 'passed');
  assert.equal(result.clock, 2000);
  assert.equal(result.calls.filter((path) => path === '/workflows/check.yml/dispatches').length, 1);
  assert.equal((await simulate({ run: queued })).reason, 'identity');
  for (const run of [
    { ...queued, head_sha: env.GITHUB_SHA },
    { ...queued, display_title: 'wrong' },
    { ...child, display_title: 'Mac mini' },
  ]) {
    const rejected = await simulate({ run });
    assert.equal(rejected.reason, 'identity');
    assert.equal(rejected.clock, 0);
  }
});

test('only a completed package and upload from the checked worker yield a release ID', async () => {
  const overrides = {
    GITHUB_EVENT_NAME: 'workflow_dispatch',
    GITHUB_WORKFLOW_REF: 'micooz/ossia/.github/workflows/mini-release.yml@refs/heads/main',
    MINI_TAG: 'v1.2.3-beta.4',
    MINI_BINDING: 'c'.repeat(64),
  };
  const steps = [
    ...job.steps.slice(0, -1),
    ...['Package macOS', 'Upload candidates'].map((name) => ({ name, conclusion: 'success' })),
  ];
  const release = await simulate({ overrides, jobs: [{ ...job, steps }] });
  assert.equal(release.id, 4);
  assert.deepEqual(release.dispatches[0].inputs, {
    parent: '8',
    attempt: '2',
    sha: env.GITHUB_SHA,
    expires: '165',
    tag: overrides.MINI_TAG,
    binding: overrides.MINI_BINDING,
  });
  const retry = await simulate({
    overrides,
    run: (_, id) => (id === 4 ? queuedRun : child),
    jobs: (_, id) => (id === 4 ? [] : [{ ...job, steps }]),
  });
  assert.equal(retry.id, 5);
  assert.deepEqual(retry.dispatches[1].inputs, { ...release.dispatches[0].inputs, expires: '300' });
  assert.equal((await simulate({ overrides })).id, undefined);
  for (const change of [
    { MINI_TAG: 'main' },
    { MINI_BINDING: 'bad' },
    { GITHUB_REF: 'refs/tags/v1.2.3' },
  ])
    assert.deepEqual((await simulate({ overrides: { ...overrides, ...change } })).calls, []);
  for (const name of ['Package macOS', 'Upload candidates']) {
    const failed = steps.map((s) => (s.name === name ? { name, conclusion: 'failure' } : s));
    const result = await simulate({ overrides, jobs: [{ ...job, steps: failed }] });
    assert.equal(result.id, undefined);
    assert.equal(result.route, 'failed');
    assert.equal(result.dispatches.length, 1);
  }
});

test('a slow token refresh can finish before the queue deadline', async () => {
  const result = await simulate({
    run: (clock) => (clock < 135000 ? queuedRun : child),
    jobs: (clock) => (clock < 135000 ? [] : [job]),
  });
  assert.equal(result.route, 'passed');
  assert.equal(result.dispatches.length, 1);
  assert.equal(result.clock, 135000);
});

test('retry a queue timeout once after cancellation with a fresh deadline and run ID', async () => {
  const result = await simulate({
    run: (_, id) => (id === 4 ? queuedRun : child),
    jobs: (_, id) => (id === 4 ? [] : [job]),
    cancelDelay: 5000,
  });
  assert.equal(result.route, 'passed');
  assert.equal(result.clock, 140000);
  assert.deepEqual(
    result.dispatches.map((d) => d.inputs.expires),
    ['165', '305'],
  );
  assert.deepEqual(
    result.calls.filter((path) => path.endsWith('/cancel')),
    ['/runs/4/cancel'],
  );
  assert.equal(result.calls.at(-1), '/runs/5/jobs');
});

test('two queue timeouts cancel both children and select hosted macOS', async () => {
  const result = await simulate({ run: queuedRun, jobs: [] });
  assert.equal(result.reason, 'queue-timeout');
  assert.equal(result.route, 'hosted');
  assert.equal(result.dispatches.length, 2);
  assert.deepEqual(
    result.calls.filter((path) => path.endsWith('/cancel')),
    ['/runs/4/cancel', '/runs/5/cancel'],
  );
});

test('never duplicate uncertain dispatches or retry on a busy runner', async () => {
  for (const options of [
    { cancelDelay: Infinity },
    { broken: '/runs/4/cancel' },
    { broken: '/runs/4/jobs' },
    { machine: (n) => ({ ...runner, busy: n > 1 }) },
  ]) {
    const result = await simulate({ run: queuedRun, jobs: [], ...options });
    assert.equal(result.route, 'hosted');
    assert.equal(result.dispatches.length, 1);
  }
});

test('a retry shares the original overall deadline', async () => {
  const result = await simulate({
    run: (_, id) => (id === 4 ? queuedRun : { ...child, status: 'in_progress' }),
    jobs: (_, id) => (id === 4 ? [] : [job]),
  });
  assert.equal(result.reason, 'budget');
  assert.equal(result.clock, 1500000);
  assert.equal(result.calls.at(-1), '/runs/5/cancel');
});

test('a failed check reported during cancellation prevents redispatch', async () => {
  const result = await simulate({
    run: queuedRun,
    cancelDelay: 5000,
    jobs: (clock) =>
      clock < 140000
        ? []
        : [
            {
              ...job,
              conclusion: 'failure',
              steps: [{ name: 'Check macOS', conclusion: 'failure' }],
            },
          ],
  });
  assert.equal(result.route, 'failed');
  assert.equal(result.dispatches.length, 1);
});

test('the retry must independently verify the private revision', async () => {
  const result = await simulate({
    run: (_, id) => (id === 4 ? queuedRun : { ...child, head_sha: env.GITHUB_SHA }),
    jobs: [],
  });
  assert.equal(result.reason, 'identity');
  assert.equal(result.dispatches.length, 2);
});
