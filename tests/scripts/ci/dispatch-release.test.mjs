import assert from 'node:assert/strict';

import { test } from 'vite-plus/test';

import { dispatchRelease } from '../../../scripts/ci/dispatch-release.mjs';

const env = {
  GITHUB_RUN_ID: '42',
  GITHUB_RUN_ATTEMPT: '1',
  GITHUB_REF_NAME: 'v1.2.3',
  GITHUB_SHA: 'a'.repeat(40),
  TAG_OBJECT: 'b'.repeat(40),
  DOCS_HASH: 'c'.repeat(64),
};
async function request(inputs = env, change = {}) {
  const windows = inputs.RELEASE_PLATFORM === 'windows';
  const workflow = windows ? 'windows-release.yml' : 'macos-release.yml';
  let title;
  return dispatchRelease(inputs, async (path, body) => {
    if (path === '/workflows/' + workflow + '/dispatches') {
      if (windows) {
        assert.equal(body.inputs.docs, inputs.DOCS_HASH);
        assert.equal(body.inputs.sha, inputs.GITHUB_SHA);
      }
      assert.equal(body.ref, 'main');
      title = 'Package ' + body.inputs.tag + ' ' + body.inputs.binding;
      return { workflow_run_id: 9 };
    }
    assert.equal(path, '/runs/9');
    return {
      id: 9,
      head_branch: 'main',
      head_sha: env.GITHUB_SHA,
      event: 'workflow_dispatch',
      path: '.github/workflows/' + workflow,
      run_attempt: 1,
      status: 'completed',
      conclusion: 'success',
      display_title: title,
      ...change,
    };
  });
}
test('bind packaging to the exact run, attempt, tag object and offline documentation', async () => {
  const { id, binding } = await request();
  assert.equal(id, 9);
  for (const change of [
    { GITHUB_RUN_ID: '43' },
    { GITHUB_RUN_ATTEMPT: '2' },
    { TAG_OBJECT: 'd'.repeat(40) },
    { GITHUB_REF_NAME: 'v1.2.4' },
    { DOCS_HASH: 'e'.repeat(64) },
  ]) {
    assert.notEqual((await request({ ...env, ...change })).binding, binding);
  }
});
test('reject stale, failed and unrelated controllers', async () => {
  for (const change of [
    { head_sha: env.TAG_OBJECT },
    { id: 10 },
    { run_attempt: 2 },
    { head_branch: 'other' },
    { path: 'check.yml' },
    { display_title: 'Package' },
    { conclusion: 'failure' },
  ])
    await assert.rejects(request(env, change));
});
test('Windows binds the platform and only prefer can promote an archive', async () => {
  const inputs = { ...env, RELEASE_PLATFORM: 'windows', WINDOWS_MODE: 'prefer' };
  const result = await request(inputs);
  assert.equal(result.id, 9);
  assert.notEqual(result.binding, (await request()).binding);
  await assert.rejects(request(inputs, { path: '.github/workflows/macos-release.yml' }));
  await assert.rejects(request({ ...inputs, WINDOWS_MODE: '' }));
  const shadow = await dispatchRelease({ ...inputs, WINDOWS_MODE: 'shadow' }, async (path) => {
    assert.equal(path, '/workflows/windows-release.yml/dispatches');
    return { workflow_run_id: 9 };
  });
  assert.deepEqual(shadow, {});
});
