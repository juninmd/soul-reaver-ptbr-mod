#!/usr/bin/env node
// Exercises tools/release.mjs against isolated temporary Git repositories.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const script = fileURLToPath(new URL('./release.mjs', import.meta.url));

function git(cwd, ...args) {
  return execFileSync('git', args, { cwd, encoding: 'utf8' }).trim();
}

function repo(version = '0.9.3') {
  const cwd = mkdtempSync(join(tmpdir(), 'release-plan-'));
  mkdirSync(join(cwd, 'installer'));
  writeFileSync(join(cwd, 'Cargo.toml'), `[workspace.package]\nversion = "${version}"\nedition = "2024"\n`);
  writeFileSync(join(cwd, 'installer', 'package.json'), `${JSON.stringify({ name: 'fixture', version }, null, 2)}\n`);
  git(cwd, 'init', '-q');
  git(cwd, 'config', 'user.name', 'Fixture');
  git(cwd, 'config', 'user.email', 'fixture@example.invalid');
  git(cwd, 'add', '.');
  git(cwd, 'commit', '-q', '-m', `chore(release): v${version} [skip ci]`);
  git(cwd, 'tag', `v${version}`);
  return cwd;
}

function commit(cwd, message) {
  writeFileSync(join(cwd, 'change.txt'), `${message}\n${Date.now()}${Math.random()}\n`);
  git(cwd, 'add', '.');
  git(cwd, 'commit', '-q', '-m', message);
}

function plan(cwd, ...args) {
  const output = execFileSync(process.execPath, [script, ...args], { cwd, encoding: 'utf8' });
  return JSON.parse(output);
}

const work = [];
try {
  // A pre-release tag must not become the base version or produce NaN.
  const prerelease = repo();
  work.push(prerelease);
  commit(prerelease, 'fix(core): first correction');
  git(prerelease, 'tag', 'v1.0.0-rc1');
  commit(prerelease, 'fix(core): second correction');
  const fixed = plan(prerelease);
  assert.equal(fixed.release, true);
  assert.equal(fixed.version, '0.9.4');
  assert.equal(fixed.tag, 'v0.9.4');
  assert.match(fixed.notes, /second correction/);
  assert.doesNotMatch(fixed.version, /NaN/);

  // --apply updates both version files and a later feat goes to the next minor.
  const applied = repo();
  work.push(applied);
  commit(applied, 'fix(core): correction');
  plan(applied, '--apply');
  assert.match(readFileSync(join(applied, 'Cargo.toml'), 'utf8'), /^version = "0\.9\.4"$/m);
  assert.equal(JSON.parse(readFileSync(join(applied, 'installer', 'package.json'), 'utf8')).version, '0.9.4');
  commit(applied, 'chore(release): v0.9.4 [skip ci]');
  git(applied, 'tag', 'v0.9.4');
  commit(applied, 'feat(tools): new capability');
  const minor = plan(applied);
  assert.equal(minor.version, '0.10.0');

  // Semver ordering beats tag creation order, and breaking changes bump major.
  const ordered = repo('0.9.3');
  work.push(ordered);
  git(ordered, 'tag', 'v0.10.0');
  commit(ordered, 'fix(core): patch after newer tag');
  assert.equal(plan(ordered).version, '0.10.1');
  commit(ordered, 'feat(core)!: drop legacy layout');
  assert.equal(plan(ordered).version, '1.0.0');

  // Chore-only commits do not publish.
  const quiet = repo();
  work.push(quiet);
  commit(quiet, 'chore(repo): purely maintenance');
  assert.deepEqual(plan(quiet), { release: false });

  console.log('release planner fixtures passed: pre-release ignored, semver ordering, apply, feat/fix/breaking/no-release');
} finally {
  for (const dir of work) rmSync(dir, { recursive: true, force: true });
}
