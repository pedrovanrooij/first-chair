// Runs the real Worker bundle in Cloudflare's local runtime and fires its schedule.
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { once } from "node:events";
import { mkdtemp, rm } from "node:fs/promises";
import { createServer } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, before, test } from "node:test";
import { setTimeout as sleep } from "node:timers/promises";

const READY_TIMEOUT_MS = 120_000; // The first start also compiles the Worker.
let port;
let worker;
let state;
let output = "";

async function freePort() {
  const server = createServer().listen(0, "127.0.0.1");
  await once(server, "listening");
  const { port: found } = server.address();
  server.close();
  await once(server, "close");
  return found;
}

async function waitFor(pattern, from, timeoutMs) {
  const deadline = Date.now() + timeoutMs;
  while (Date.now() < deadline) {
    if (pattern.test(output.slice(from))) return;
    if (worker.exitCode !== null) break;
    await sleep(50);
  }
  assert.fail(`Did not see ${pattern} in the Worker output:\n${output}`);
}

/** Fires the schedule as if it were `time`, then waits for `expected` in the log. */
async function fireAt(time, expected) {
  const from = output.length;
  const query = new URLSearchParams({
    cron: "*/30 10-23,0 * * *",
    time: String(Date.parse(time)),
    format: "json",
  });
  const response = await fetch(`http://127.0.0.1:${port}/cdn-cgi/local/scheduled?${query}`);
  assert.equal(response.status, 200);
  assert.equal((await response.json()).outcome, "ok");
  await waitFor(expected, from, 10_000);
}

before(async () => {
  port = await freePort();
  state = await mkdtemp(join(tmpdir(), "first-chair-e2e-"));
  worker = spawn(
    "node_modules/.bin/wrangler",
    ["dev", "--ip", "127.0.0.1", "--port", String(port), "--persist-to", state],
    {
      detached: true, // Its own process group, so `after` can stop the runtime too.
      env: { ...process.env, CI: "1", WRANGLER_SEND_METRICS: "false" },
      stdio: ["ignore", "pipe", "pipe"],
    },
  );
  for (const stream of [worker.stdout, worker.stderr]) {
    stream.on("data", (chunk) => (output += chunk));
  }
  await waitFor(/Ready on/, 0, READY_TIMEOUT_MS);
});

after(async () => {
  if (worker?.exitCode === null) {
    process.kill(-worker.pid, "SIGTERM");
    await once(worker, "exit");
  }
  if (state) await rm(state, { recursive: true, force: true });
});

test("checks during the window", async () => {
  await fireAt("2026-12-24T04:00:00-07:00", /check: no resorts yet/);
});

test("does nothing outside the window", async () => {
  await fireAt("2026-12-24T03:30:00-07:00", /skipped: outside window/);
});
