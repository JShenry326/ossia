import { appendFileSync } from 'node:fs';
import { setTimeout as delay } from 'node:timers/promises';
import { pathToFileURL } from 'node:url';

const repo = 'https://api.github.com/repos/micooz/ossia-ci/actions';
// Allow a 100s token request, runner backoff and another acquisition attempt.
// Preflight accepts deadlines at most 180s ahead of the worker clock.
const queueTimeout = 135_000;
const startWindowSeconds = 165;
const hosted = (reason) => ({ route: 'hosted', reason });
const failed = (reason) => ({ route: 'failed', reason });

const retryDelays = [2000, 4000, 8000, 16000];

async function request(path, body, timeout) {
  const response = await fetch(repo + path, {
    method: body ? 'POST' : 'GET',
    headers: {
      Authorization: 'Bearer ' + process.env.NATIVE_TOKEN,
      Accept: 'application/vnd.github+json',
      'X-GitHub-Api-Version': '2026-03-10',
    },
    body: body && JSON.stringify(body),
    redirect: 'error',
    signal: AbortSignal.timeout(timeout),
  });
  if (!response.ok)
    throw Object.assign(new Error('GitHub API unavailable'), { status: response.status });
  if (!path.endsWith('/cancel')) return response.json();
}

/** Only infrastructure failures can select the hosted runner after dispatch. */
export async function routeNative(env, send = request, now = Date.now, sleep = delay) {
  const {
    GITHUB_RUN_ID: runId,
    GITHUB_RUN_ATTEMPT: runAttempt,
    GITHUB_SHA: sha,
    NATIVE_MODE: configuredMode,
  } = env;
  // A manual diagnostic can only request the worker's source-free probe.
  const smoke =
    env.GITHUB_EVENT_NAME === 'workflow_dispatch' &&
    env.GITHUB_WORKFLOW_REF ===
      'micooz/ossia/.github/workflows/native-controller.yml@refs/heads/main';
  const windows = env.NATIVE_PLATFORM === 'windows';
  const releaseWorkflow = windows ? 'windows-release' : 'macos-release';
  const release =
    env.GITHUB_EVENT_NAME === 'workflow_dispatch' &&
    env.GITHUB_WORKFLOW_REF ===
      `micooz/ossia/.github/workflows/${releaseWorkflow}.yml@refs/heads/main` &&
    /^v\d+\.\d+\.\d+(-beta\.\d+)?$/.test(env.NATIVE_TAG) &&
    /^[0-9a-f]{64}$/.test(env.NATIVE_BINDING);
  if (env.NATIVE_PLATFORM !== undefined && !['windows', 'macos'].includes(env.NATIVE_PLATFORM))
    return hosted('disabled');
  if (
    windows &&
    ((!smoke &&
      !release &&
      (env.GITHUB_EVENT_NAME !== 'push' ||
        env.GITHUB_WORKFLOW_REF !== 'micooz/ossia/.github/workflows/check.yml@refs/heads/main')) ||
      env.GITHUB_REF_PROTECTED !== 'true' ||
      !/^[0-9a-f]{40}$/.test(sha) ||
      !/^[1-9][0-9]*$/.test(runId) ||
      !/^[1-9][0-9]*$/.test(runAttempt))
  )
    return hosted('disabled');
  const workflow = windows ? 'windows.yml' : 'check.yml';
  const machine = windows ? 'ossia-win' : 'ossia-m6';
  const labels = windows
    ? ['self-hosted', 'windows', 'x64', machine]
    : ['self-hosted', 'macos', 'arm64', machine];
  const parent = smoke ? 'smoke' : runId;
  const attempt = smoke ? runId : runAttempt;
  const mode = smoke ? 'prefer' : configuredMode;
  if (
    !['prefer', 'shadow'].includes(mode) ||
    (!smoke && !release && env.GITHUB_EVENT_NAME !== 'push') ||
    env.GITHUB_REF !== 'refs/heads/main' ||
    env.GITHUB_REPOSITORY !== 'micooz/ossia' ||
    !/^[0-9a-f]{40}$/.test(env.NATIVE_REVISION) ||
    !env.NATIVE_TOKEN
  )
    return hosted('disabled');

  const deadline = now() + (release || windows ? 45 : 25) * 60_000;
  // A lost POST response may still mean the dispatch or cancellation succeeded.
  async function api(path, body, until = deadline, visibleBy = 0) {
    for (let index = 0; ; index++) {
      try {
        const timeout = index === 0 ? 10000 : Math.min(10000, until - now());
        return await send(path, body, timeout);
      } catch (error) {
        const status = error.status;
        const network = error instanceof TypeError || error.name === 'TimeoutError';
        const transient =
          network || status === 408 || status >= 500 || (status === 404 && now() < visibleBy);
        const wait = retryDelays[index];
        const retry = !body && transient && wait !== undefined && now() + wait < until;
        // Never print response bodies, headers or exception messages.
        const reason = status ? 'HTTP ' + status : network ? error.name : 'unexpected error';
        console.warn(
          `GitHub API ${body ? 'POST' : 'GET'} ${path} failed (${reason}), attempt ${index + 1}: ` +
            (retry ? `retrying in ${wait} ms` : 'no retry'),
        );
        if (!retry) throw error;
        await sleep(wait);
        if (now() >= until) throw error;
      }
    }
  }

  const findRunner = async () =>
    (await api('/runners')).runners.find(
      (runner) =>
        runner.name === machine &&
        labels.every((label) => runner.labels.some(({ name }) => name.toLowerCase() === label)),
    );
  try {
    const runner = await findRunner();
    if (runner?.status !== 'online' || runner.busy !== false) return hosted('unavailable');
    const result = await dispatch(runner, true);
    if (!['queue-timeout', 'setup-failure'].includes(result.reason)) return result;

    const live = await findRunner();
    if (
      live?.id !== runner.id ||
      live.status !== 'online' ||
      live.busy !== false ||
      now() + queueTimeout >= deadline
    )
      return result;
    console.log(`Retrying ${machine} dispatch after ${result.reason}`);
    return await dispatch(live, false);
  } catch {
    return hosted('api-unavailable');
  }

  async function dispatch(runner, canRetry) {
    const start = now();
    const inputs = {
      parent,
      attempt,
      sha,
      expires: String(Math.floor(start / 1000) + startWindowSeconds),
    };
    if (release) Object.assign(inputs, { tag: env.NATIVE_TAG, binding: env.NATIVE_BINDING });
    const { workflow_run_id: id } = await api(`/workflows/${workflow}/dispatches`, {
      ref: 'main',
      inputs,
    });
    if (!Number.isSafeInteger(id) || id <= 0) return hosted('no-dispatch-receipt');
    if (mode === 'shadow') return hosted('shadow');
    // GitHub can acknowledge a dispatch before its run and jobs are visible.
    const visibleBy = now() + 30000;
    const run = '/runs/' + id;
    const abort = () => {
      void api(run + '/cancel', {}).finally(() => process.exit(130));
    };
    let finished = false;
    let cancelling;
    try {
      process.once('SIGINT', abort);
      process.once('SIGTERM', abort);
      let offline;
      let started = false;
      while (true) {
        const until = Math.min(
          deadline,
          cancelling !== undefined ? cancelling + 30000 : started ? deadline : start + queueTimeout,
        );
        const child = await api(run, undefined, until, visibleBy);
        if (
          child.id !== id ||
          child.run_attempt !== 1 ||
          child.head_sha !== env.NATIVE_REVISION ||
          child.event !== 'workflow_dispatch' ||
          child.path !== `.github/workflows/${workflow}`
        )
          return failed('identity');
        // A queued dispatch initially reports the workflow name as its title.
        if (
          child.display_title !== `${windows ? 'Windows' : 'Ossia'} ${parent}.${attempt} ${sha}`
        ) {
          if (
            child.status === 'queued' &&
            (windows
              ? ['Windows', 'Windows Check'].includes(child.display_title)
              : child.display_title === 'Mac mini') &&
            now() - start < 15000
          ) {
            await sleep(2000);
            continue;
          }
          return failed('identity');
        }
        const { jobs } = await api(run + '/jobs', undefined, until, visibleBy);
        const job = jobs.find(({ name }) => name === (windows ? 'windows' : 'mac'));
        const step = (name) => job?.steps?.find((s) => s.name === name)?.conclusion;
        if (job?.runner_id && job.runner_id !== runner.id) return failed('runner');
        if (
          step('Check macOS') === 'failure' ||
          step('Check Windows') === 'failure' ||
          step('Package Windows') === 'failure' ||
          step('Package macOS') === 'failure' ||
          step('Upload candidates') === 'failure' ||
          step('Validate source') === 'failure' ||
          step('Fetch trusted main') === 'failure'
        )
          return failed('check');
        if (child.status === 'completed') {
          finished = true;
          if (step('Preflight') === 'failure' || step('Download source') === 'failure')
            return hosted('setup-failure');
          if (child.conclusion === 'timed_out') return hosted('preflight-or-timeout');
          if (cancelling !== undefined && child.conclusion === 'cancelled')
            return hosted('queue-timeout');
          if (
            child.conclusion === 'success' &&
            job?.conclusion === 'success' &&
            job.runner_id === runner.id &&
            ['Preflight', 'Validate source'].every((name) => step(name) === 'success') &&
            (windows
              ? [
                  'Download source',
                  ...(release ? ['Package Windows', 'Upload candidates'] : ['Check Windows']),
                  'Clean Windows',
                ]
              : [
                  'Download source',
                  'Fetch trusted main',
                  ...(release ? ['Package macOS', 'Upload candidates'] : ['Check macOS']),
                ]
            ).every((name) => step(name) === (smoke ? 'skipped' : 'success'))
          ) {
            if (release) return { route: 'passed', reason: 'verified', id };
            return { route: 'passed', reason: 'verified' };
          }
          return failed('incomplete-or-failed');
        }
        // Step logs can lag the worker while GitHub uploads results.
        if (job?.runner_id === runner.id && job.status === 'in_progress') started = true;
        if (now() >= deadline) return hosted('budget');
        // A cancellation receipt only acknowledges the request. Wait for a terminal
        // result before dispatching another child for the same public attempt.
        if (cancelling !== undefined) {
          if (now() - cancelling >= 30_000) return hosted('cancel-unconfirmed');
          await sleep(5000);
          continue;
        }
        if (!started && now() - start >= queueTimeout) {
          if (!canRetry) return hosted('queue-timeout');
          cancelling = now();
          await api(run + '/cancel', {});
          continue;
        }
        if (started) {
          const live = await findRunner();
          if (live?.id === runner.id && live.status === 'online') offline = undefined;
          else offline ??= now();
          if (offline !== undefined && now() - offline >= 90000) return hosted('offline');
        }
        await sleep(started ? 15000 : 5000);
      }
    } finally {
      process.off('SIGINT', abort);
      process.off('SIGTERM', abort);
      if (!finished && cancelling === undefined) {
        try {
          await api(run + '/cancel', {});
        } catch {
          console.warn('Could not confirm child cancellation');
        }
      }
    }
  }
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const { route, reason, id } = await routeNative(process.env);
  appendFileSync(process.env.GITHUB_OUTPUT, `route=${route}\nreason=${reason}\n`);
  if (id) appendFileSync(process.env.GITHUB_OUTPUT, `id=${id}\n`);
  console.log(
    `${process.env.NATIVE_PLATFORM === 'windows' ? 'Windows' : 'macOS'} route: ${route} (${reason})`,
  );
}
