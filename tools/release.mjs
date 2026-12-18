#!/usr/bin/env node
// Semantic release helper: next version from Conventional Commits since the last v* tag.
//   node tools/release.mjs            -> prints JSON {release, version, tag, notes}
//   node tools/release.mjs --apply    -> also bumps Cargo.toml and installer/package.json
import { execFileSync } from 'node:child_process';
import { readFileSync, writeFileSync } from 'node:fs';

const git = (...args) => execFileSync('git', args, { encoding: 'utf8' }).trim();
const packageVersion = /^version = "(\d+\.\d+\.\d+)"/m.exec(readFileSync('Cargo.toml', 'utf8'))[1];
// Only plain vX.Y.Z tags count: a pre-release like v1.2.0-rc1 would parse as NaN and break the bump.
const lastTag = git('tag', '--list', 'v[0-9]*', '--merged', 'HEAD')
  .split('\n')
  .map(tag => tag.trim())
  .filter(tag => /^v\d+\.\d+\.\d+$/.test(tag))
  .sort((a, b) => {
    const [x, y] = [a, b].map(tag => tag.slice(1).split('.').map(Number));
    return x[0] - y[0] || x[1] - y[1] || x[2] - y[2];
  })
  .at(-1) ?? '';
// No tag yet: start after the last release commit (which already set the version in Cargo.toml),
// so commits that were already versioned are not counted again.
const lastRelease = lastTag ? '' : git('log', '-1', '--format=%H', '-E', '--grep=^chore\\(release\\): v[0-9]+\\.[0-9]+\\.[0-9]+');
const since = lastTag || lastRelease;
const current = lastTag ? lastTag.slice(1) : packageVersion;

const log = git('log', since ? `${since}..HEAD` : 'HEAD', '--no-merges', '--format=%H%x1f%s%x1f%b%x1e');
const groups = { breaking: [], feat: [], fix: [], perf: [] };
for (const entry of log.split('\x1e').map(e => e.trim()).filter(Boolean)) {
  const [hash, subject, body = ''] = entry.split('\x1f');
  const m = subject.match(/^(\w+)(\([^)]*\))?(!)?:\s*(.+)$/);
  if (!m || /^chore\(release\)/.test(subject)) continue;
  const [, type, scope = '', bang, text] = m;
  const line = `- ${scope ? `**${scope.slice(1, -1)}:** ` : ''}${text} (${hash.slice(0, 7)})`;
  if (bang || /^BREAKING CHANGE:/m.test(body)) groups.breaking.push(line);
  else if (groups[type]) groups[type].push(line);
}

let [major, minor, patch] = current.split('.').map(Number);
if (groups.breaking.length) { major++; minor = 0; patch = 0; }
else if (groups.feat.length) { minor++; patch = 0; }
else if (groups.fix.length || groups.perf.length) patch++;
else { console.log(JSON.stringify({ release: false })); process.exit(0); }

const version = `${major}.${minor}.${patch}`;
const section = (title, lines) => (lines.length ? `### ${title}\n${lines.join('\n')}\n\n` : '');
const notes = section('Mudanças incompatíveis', groups.breaking) + section('Novidades', groups.feat) + section('Correções', groups.fix) + section('Desempenho', groups.perf);

if (process.argv.includes('--apply')) {
  const cargo = readFileSync('Cargo.toml', 'utf8').replace(/^version = "\d+\.\d+\.\d+"/m, `version = "${version}"`);
  writeFileSync('Cargo.toml', cargo);
  const pkg = JSON.parse(readFileSync('installer/package.json', 'utf8'));
  pkg.version = version;
  writeFileSync('installer/package.json', `${JSON.stringify(pkg, null, 2)}\n`);
}
console.log(JSON.stringify({ release: true, version, tag: `v${version}`, notes }));
