import assert from 'node:assert/strict';

import { test } from 'vite-plus/test';

import { checkDependencies } from '../../../scripts/package/windows-runtime.mjs';

test('reject startup DirectML imports even if the build machine supplies the DLL', () => {
  const normal = '  Image has the following dependencies:\r\n\r\n    KERNEL32.dll\r\n';
  const delay = '  Image has the following delay load dependencies:\r\n\r\n    DirectML.dll\r\n';
  assert.throws(() => checkDependencies(normal + '    DIRECTML.dll\r\n' + delay), /DirectML/);
  assert.throws(() => checkDependencies(''), /dependencies/);
  checkDependencies(normal + delay);
  checkDependencies(normal);
});
