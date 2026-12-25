// Runs the real Worker bundle in Cloudflare's local runtime and fires its schedule.
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { once } from "node:events";
import { mkdtemp, readFile, rm } from "node:fs/promises";
import { createServer as createSite } from "node:http";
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
let site; // Stands in for the resorts' websites.
let respond;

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
  await waitFor(expected, from, 15_000);
}

before(async () => {
  port = await freePort();
  state = await mkdtemp(join(tmpdir(), "first-chair-e2e-"));
  site = createSite((request, response) => respond(request, response)).listen(0, "127.0.0.1");
  await once(site, "listening");
  worker = spawn(
    "node_modules/.bin/wrangler",
    ["dev", "--ip", "127.0.0.1", "--port", String(port), "--persist-to", state,
      "--var", `TEST_SITE:http://127.0.0.1:${site.address().port}`],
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
  site?.closeAllConnections();
  site?.close();
  if (state) await rm(state, { recursive: true, force: true });
});

const sample = await readFile("crates/resorts/tests/samples/brundage-2026-12-24.html", "utf8");
const page = (request, response) => {
  assert.equal(request.url, "/on-the-mountain/snow-report/");
  response.end(sample);
};

test("reads the snow report during the window", async () => {
  respond = page;
  await fireAt(
    "2026-12-24T13:00:00-07:00",
    /"event":"snow_report","new_snow_inches":0\.0,"reported_at":"2026-12-24T19:32:00Z","resort":"brundage"/,
  );
});

test("waits when the report is from before the reset", async () => {
  respond = page;
  await fireAt("2026-12-25T04:00:00-07:00", /"event":"snow_report_not_updated_yet"/);
});

test("logs an error when the site is down", async () => {
  respond = (_, response) => response.writeHead(503).end("Down");
  await fireAt(
    "2026-12-24T13:00:00-07:00",
    /"error":"HTTP 503","event":"snow_report_unavailable","resort":"brundage"/,
  );
});

test("gives up on a site that never answers", async () => {
  respond = () => {};
  await fireAt(
    "2026-12-24T13:00:00-07:00",
    /"error":"no answer within 10 seconds","event":"snow_report_unavailable"/,
  );
});

test("logs an error when the page has changed", async () => {
  respond = (_, response) => response.end("<html>New design!</html>");
  await fireAt("2026-12-24T13:00:00-07:00", /"event":"snow_report_unreadable"/);
});

test("does not visit the site outside the window", async () => {
  let visits = 0;
  respond = (_, response) => {
    visits += 1;
    response.end(sample);
  };
  await fireAt("2026-12-24T03:30:00-07:00", /"event":"outside_window"/);
  assert.equal(visits, 0);
});
