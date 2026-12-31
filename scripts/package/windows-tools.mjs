import { execFileSync } from 'node:child_process';
import path from 'node:path';

/** Use the same MSVC installation for the release cache, toolset check and import checks. */
export function visualStudioPath() {
  const programs = process.env['ProgramFiles(x86)'];
  const vs = execFileSync(
    path.join(programs, 'Microsoft Visual Studio/Installer/vswhere.exe'),
    [
      '-latest',
      '-products',
      '*',
      '-requires',
      'Microsoft.VisualStudio.Component.VC.Tools.x86.x64',
      '-property',
      'installationPath',
    ],
    { encoding: 'utf8' },
  ).trim();
  if (!vs) throw new Error('MSVC not found');
  return vs;
}
