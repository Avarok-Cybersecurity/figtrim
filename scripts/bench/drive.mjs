// Runs every benchmark workload in 5 fresh processes, in random order, and appends one JSON line
// per cell to bench/results/<date>-<machine>.jsonl with the machine and the 1-minute load
// recorded on each line. Waits while the load is at or above --max-load.
// Usage: node scripts/bench/drive.mjs --max-load <n> [--reps 5]
import { execFileSync, spawnSync } from 'node:child_process';
import { appendFileSync, mkdirSync } from 'node:fs';
import os from 'node:os';

const arg = (name) => {
  const i = process.argv.indexOf(`--${name}`);
  return i < 0 ? undefined : process.argv[i + 1];
};
const maxLoad = Number(arg('max-load'));
if (!(maxLoad > 0)) throw new Error('usage: drive.mjs --max-load <n> [--reps 5]');
const reps = Number(arg('reps') ?? '5');
const root = new URL('../..', import.meta.url).pathname;
const bin = `${root}target/release/figtrim-bench`;

execFileSync('cargo', ['build', '--release', '--locked', '-p', 'figtrim-bench'], {
  cwd: root,
  stdio: 'inherit',
  env: { ...process.env, CARGO_BUILD_JOBS: '4' },
});

const sh = (cmd, args) => execFileSync(cmd, args, { encoding: 'utf8' }).trim();
const machine = {
  cpu: os.cpus()[0].model,
  cores: os.cpus().length,
  ramGB: Math.round(os.totalmem() / 2 ** 30),
  os: `${os.type()} ${os.release()} ${os.arch()}`,
  rustc: sh('rustc', ['--version']),
};
const workloads = sh(bin, ['list']).split('\n');

function waitQuiet() {
  while (os.loadavg()[0] >= maxLoad) spawnSync('sleep', ['20']);
}
function shuffle(a) {
  for (let i = a.length - 1; i > 0; i--) {
    const j = Math.floor(Math.random() * (i + 1));
    [a[i], a[j]] = [a[j], a[i]];
  }
  return a;
}

const stamp = new Date().toISOString().slice(0, 10);
const host = machine.cpu.replace(/[^A-Za-z0-9]+/g, '-').toLowerCase();
mkdirSync(`${root}bench/results`, { recursive: true });
const out = `${root}bench/results/${stamp}-${host}.jsonl`;
const plan = [];
for (let rep = 1; rep <= reps; rep++) plan.push(...shuffle(workloads.map((w) => [w, rep])));
let done = 0;
for (const [workload, rep] of plan) {
  waitQuiet();
  const load1 = Number(os.loadavg()[0].toFixed(2));
  for (const line of sh(bin, [workload]).split('\n')) {
    appendFileSync(out, JSON.stringify({ ...JSON.parse(line), rep, load1, ...machine }) + '\n');
  }
  done += 1;
  console.log(`${done}/${plan.length} ${workload} (load ${load1})`);
}
console.log(`wrote ${out}`);
