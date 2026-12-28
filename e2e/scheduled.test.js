// Runs the real Worker bundle in Cloudflare's local runtime and fires its schedule.
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { once } from "node:events";
import { mkdtemp, readFile, rm } from "node:fs/promises";
import { createServer as createSite } from "node:http";
import { createServer } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, before, beforeEach, test } from "node:test";
import { setTimeout as sleep } from "node:timers/promises";

const READY_TIMEOUT_MS = 120_000; // The first start also compiles the Worker.
let port;
let worker;
let state;
let output = "";
let site; // Stands in for the resorts' websites.
let respond;
let light; // Stands in for TP-Link and the plug: 0 is off, 1 is on.
let commands; // Every on or off command TP-Link received.
let tpLink;

const { triggers } = JSON.parse(
  (await readFile("wrangler.jsonc", "utf8")).replace(/^\s*\/\/.*$/gm, ""),
);
const [CRON] = triggers.crons;
const TOKEN = "made-up-token";
const DEVICE_ID = "made-up-device";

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
    cron: CRON,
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
  site = createSite((request, response) =>
    (request.method === "POST" ? tpLink : respond)(request, response)).listen(0, "127.0.0.1");
  await once(site, "listening");
  worker = spawn(
    "node_modules/.bin/wrangler",
    ["dev", "--ip", "127.0.0.1", "--port", String(port), "--persist-to", state,
      "--var", `TEST_SITE:http://127.0.0.1:${site.address().port}`,
      "--var", "SNOW_THRESHOLD_INCHES_BRUNDAGE:4.5",
      "--var", `TPLINK_TOKEN:${TOKEN}`, "--var", `TPLINK_DEVICE_ID_BRUNDAGE:${DEVICE_ID}`],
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

beforeEach(() => {
  light = 0;
  commands = [];
  tpLink = workingTpLink;
});

/** Answers like TP-Link's cloud: one request reads the plug, the other switches it. */
async function workingTpLink(request, response) {
  assert.equal(request.url, "/");
  const { method, params } = JSON.parse(Buffer.concat(await request.toArray()));
  assert.equal(method, "passthrough");
  assert.equal(params.token, TOKEN);
  assert.equal(params.deviceId, DEVICE_ID);
  const command = params.requestData.system.set_relay_state;
  if (command) {
    light = command.state;
    commands.push(light);
  }
  const system = command
    ? { set_relay_state: { err_code: 0 } }
    : { get_sysinfo: { relay_state: light, err_code: 0 } };
  response.end(JSON.stringify({ error_code: 0, result: { responseData: { system } } }));
}

const refuse = (error_code, msg) => (_, response) =>
  response.end(JSON.stringify({ error_code, msg }));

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

const snowing = (inches) => (_, response) => {
  const [before, base] = sample.split(/(?=<h2 class="weather-conditions-widget-title">Base)/);
  const fresh = /(Since 4:30 PM<\/span>\s*<span class="snow-fall">)0/;
  assert.match(base, fresh);
  response.end(before + base.replace(fresh, `$1${inches}`));
};
const snowy = snowing(5);
const NOON = "2026-12-24T13:00:00-07:00";

test("turns the light on when there is enough snow, and only once", async () => {
  respond = snowy;
  await fireAt(NOON, /"event":"light_switched","light":"on","resort":"brundage"/);
  assert.equal(light, 1);
  await fireAt(NOON, /"event":"light_unchanged","light":"on"/);
  assert.deepEqual(commands, [1]);
});

test("turns the light off when there is less snow than the variable in Cloudflare", async () => {
  respond = snowing(4);
  light = 1;
  await fireAt(NOON, /"event":"light_switched","light":"off"/);
  assert.deepEqual(commands, [0]);
});

test("ignores the day before's snow until the resort updates its report", async () => {
  respond = snowy;
  await fireAt("2026-12-24T17:00:00-07:00", /"event":"light_switched","light":"on"/);
  await fireAt("2026-12-24T18:00:00-07:00", /"event":"light_switched","light":"off"/);
  // The page still shows the same report the next morning.
  await fireAt("2026-12-25T04:00:00-07:00", /"event":"light_unchanged","light":"off"/);
  respond = (request, response) => {
    const end = response.end.bind(response);
    response.end = (body) => end(body.replace("(Last Updated 12/24/26", "(Last Updated 12/25/26"));
    snowy(request, response);
  };
  await fireAt("2026-12-25T13:00:00-07:00", /"event":"light_switched","light":"on"/);
  assert.deepEqual(commands, [1, 0, 1]);
});

test("turns the light off at 6 PM, whatever the snow, without visiting the site", async () => {
  let visits = 0;
  respond = (request, response) => {
    visits += 1;
    snowy(request, response);
  };
  light = 1;
  await fireAt("2026-12-24T18:00:00-07:00", /"event":"light_switched","light":"off"/);
  assert.deepEqual(commands, [0]);
  assert.equal(visits, 0);
  await fireAt("2026-12-24T18:00:00-07:00", /"event":"light_unchanged","light":"off"/);
  assert.deepEqual(commands, [0]);
});

test("the schedule in Cloudflare covers 4 AM to 6 PM in winter and summer", () => {
  const [minutes, hours, ...days] = CRON.split(" ");
  assert.equal(minutes, "*/30");
  assert.deepEqual(days, ["*", "*", "*"]);
  const covered = new Set(hours.split(",").flatMap((part) => {
    const [first, last = first] = part.split("-").map(Number);
    return Array.from({ length: last - first + 1 }, (_, i) => first + i);
  }));
  for (const offset of [7, 6]) {
    for (let hour = 4; hour <= 18; hour += 1) {
      const utc = (hour + offset) % 24;
      assert.ok(covered.has(utc), `${hour}:00 at UTC-${offset} is ${utc}:00 UTC`);
    }
  }
});

test("leaves the light alone when the report can't be read", async () => {
  respond = (_, response) => response.writeHead(503).end("Down");
  light = 1;
  await fireAt(NOON, /"event":"light_unchanged","light":"on"/);
  assert.deepEqual(commands, []);
});

test("reports an invalid token, even when the snow report is down", async () => {
  respond = (_, response) => response.writeHead(503).end("Down");
  tpLink = refuse(-20651, "Token expired");
  await fireAt(
    "2026-12-25T04:00:00-07:00",
    /"code":-20651,"event":"tplink_token_invalid","resort":"brundage"/,
  );
});

test("reports an offline light and a broken TP-Link", async () => {
  respond = page;
  tpLink = refuse(-20571, "Device is offline");
  await fireAt(NOON, /"event":"light_offline"/);
  tpLink = (_, response) => response.writeHead(502).end();
  await fireAt(NOON, /"error":"HTTP 502","event":"tplink_unavailable"/);
});

// Keep this test last, so it sees everything the others logged.
test("never logs the token or the device ID", () => {
  assert.match(output, /light_switched/);
  assert.doesNotMatch(output, new RegExp(`${TOKEN}|${DEVICE_ID}`));
});
