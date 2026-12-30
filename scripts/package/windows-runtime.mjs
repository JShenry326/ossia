import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';

import { visualStudioPath } from './windows-tools.mjs';

function toolsVersion(vs) {
  return fs
    .readFileSync(path.join(vs, 'VC/Auxiliary/Build/Microsoft.VCToolsVersion.default.txt'), 'utf8')
    .trim();
}

/** DirectML is optional. Only the ordinary imports must work without it. */
export function checkDependencies(output) {
  const normal = output
    .split('Image has the following dependencies:')[1]
    ?.split('Image has the following delay load dependencies:')[0];
  if (!normal || !/^\s*kernel32\.dll\s*$/im.test(normal))
    throw new Error('Cannot read Windows executable dependencies');
  if (/^\s*directml\.dll\s*$/im.test(normal))
    throw new Error('DirectML.dll must not be a startup dependency');
}

/** Check the installed executable even on machines that already have DirectML. */
export function verifyWindowsImports(executable) {
  const vs = visualStudioPath();
  const dumpbin = path.join(vs, 'VC/Tools/MSVC', toolsVersion(vs), 'bin/Hostx64/x64/dumpbin.exe');
  checkDependencies(
    execFileSync(dumpbin, ['/nologo', '/dependents', executable], {
      encoding: 'utf8',
      env: { ...process.env, VSLANG: '1033' },
    }),
  );
}
