import assert from "node:assert/strict";
import { test } from "node:test";
import { findProblems, parseArguments, parseEvent, queryRequest } from "./logs.js";

const at = (time) => Date.parse(time);
const SNOW = { event: "snow_report", resort: "brundage", new_snow_inches: 7 };
const LIGHT = { event: "light_unchanged", resort: "brundage", light: "on" };

/** A healthy pair of log lines for each time. */
const checks = (...times) =>
  times.flatMap((time) => [
    { time: at(time) + 2_000, ...SNOW },
    { time: at(time) + 3_000, ...LIGHT },
  ]);

const FROM = at("2026-12-25T04:00:00-07:00");
const NOW = at("2026-12-25T05:20:00-07:00");
const HEALTHY = checks(
  "2026-12-25T04:00:00-07:00",
  "2026-12-25T04:30:00-07:00",
  "2026-12-25T05:00:00-07:00",
);

test("a healthy morning has no problems", () => {
  assert.deepEqual(findProblems(HEALTHY, FROM, NOW), []);
});

test("errors are grouped by name, with their details", () => {
  const error = (time) => ({
    time: at(time), event: "tplink_token_invalid", resort: "brundage", code: -20651,
  });
  const events = [
    ...HEALTHY,
    error("2026-12-25T04:00:04-07:00"),
    error("2026-12-25T04:30:04-07:00"),
  ];
  assert.deepEqual(findProblems(events, FROM, NOW), [
    'tplink_token_invalid, 2 times, last on Dec 25, 4:30 AM: {"resort":"brundage","code":-20651}',
  ]);
});

test("an event nobody has described yet counts as a problem", () => {
  const events = [...HEALTHY, { time: at("2026-12-25T04:00:04-07:00"), event: "surprise" }];
  assert.match(findProblems(events, FROM, NOW)[0], /^surprise, 1 time, /);
});

test("a missing check is a problem", () => {
  const events = HEALTHY.filter(({ time }) => time < at("2026-12-25T04:30:00-07:00"));
  assert.deepEqual(findProblems(events, FROM, NOW), [
    "2 checks did not run, last on Dec 25, 5:00 AM",
  ]);
});

test("a check that stopped before the light is a problem", () => {
  const events = HEALTHY.filter(
    ({ time, event }) => !(event === LIGHT.event && time > at("2026-12-25T05:00:00-07:00")),
  );
  assert.deepEqual(findProblems(events, FROM, NOW), [
    "1 check stopped before reaching the light, last on Dec 25, 5:00 AM",
  ]);
});

test("a failed light still means the check reached it", () => {
  const events = HEALTHY.map((event) =>
    event.event === LIGHT.event ? { ...event, event: "light_offline" } : event);
  const found = findProblems(events, FROM, NOW);
  assert.equal(found.length, 1);
  assert.match(found[0], /^light_offline, 3 times/);
});

test("the current check gets time to finish", () => {
  assert.deepEqual(findProblems(HEALTHY, FROM, at("2026-12-25T05:40:00-07:00")), []);
  assert.equal(findProblems(HEALTHY, FROM, at("2026-12-25T05:45:00-07:00")).length, 1);
});

test("after 5 PM only the 6 PM switch-off is expected, in winter or summer", () => {
  for (const [last, off, night] of [
    ["2026-12-25T17:00:00-07:00", "2026-12-25T18:00:00-07:00", "2026-12-26T03:59:00-07:00"],
    ["2027-07-01T17:00:00-06:00", "2027-07-01T18:00:00-06:00", "2027-07-02T03:59:00-06:00"],
  ]) {
    const switchedOff = { time: at(off) + 1_000, ...LIGHT, event: "light_switched", light: "off" };
    assert.deepEqual(findProblems([...checks(last), switchedOff], at(last), at(night)), []);
    assert.match(findProblems(checks(last), at(last), at(night))[0], /^1 check did not run, .*6:00 PM$/);
    assert.match(findProblems([], at(last), at(night))[0], /^2 checks did not run, /);
  }
});

test("reads our events, and ignores Cloudflare's own lines", () => {
  const timestamp = NOW;
  const parsed = { time: NOW, ...LIGHT };
  // Cloudflare can return a JSON line already parsed, or as text.
  assert.deepEqual(parseEvent({ timestamp, source: LIGHT }), parsed);
  assert.deepEqual(parseEvent({ timestamp, source: { message: JSON.stringify(LIGHT) } }), parsed);
  assert.deepEqual(parseEvent({ timestamp, source: JSON.stringify(LIGHT) }), parsed);
  assert.deepEqual(
    parseEvent({ timestamp, source: {}, $metadata: { message: JSON.stringify(LIGHT) } }),
    parsed,
  );
  assert.equal(parseEvent({ timestamp, source: { message: "*/30 10-23,0 * * *" } }), null);
  assert.equal(parseEvent({ timestamp, $metadata: {} }), null);
});

test("a crash is a problem", () => {
  const crash = parseEvent({
    timestamp: NOW,
    source: { message: "Exceeded CPU Limit" },
    $metadata: { level: "error" },
  });
  assert.deepEqual(crash, { time: NOW, event: "uncaught_error", message: "Exceeded CPU Limit" });
});

test("looks back 24 hours unless told otherwise", () => {
  assert.deepEqual(parseArguments([]), { hours: 24, all: false });
  assert.deepEqual(parseArguments(["5"]), { hours: 5, all: false });
  assert.deepEqual(parseArguments(["--all", "0.5"]), { hours: 0.5, all: true });
  assert.deepEqual(parseArguments(["168", "--all"]), { hours: 168, all: true });
  for (const bad of [["0"], ["169"], ["soon"], ["-1"], ["5", "6"], ["--al"], [""]]) {
    assert.throws(() => parseArguments(bad), /usage/i, bad.join(" "));
  }
});

test("asks only for this Worker's logs", () => {
  const { url, options } = queryRequest({ CLOUDFLARE_ACCOUNT_ID: "account" }, 1, 2);
  assert.equal(new URL(url).hostname, "api.cloudflare.com");
  assert.match(url, /\/accounts\/account\/workers\/observability\//);
  const { timeframe, parameters } = JSON.parse(options.body);
  assert.deepEqual(timeframe, { from: 1, to: 2 });
  assert.deepEqual(parameters.filters.map(({ key, value }) => [key, value]),
    [["$metadata.service", "first-chair"]]);
});

test("uses the token it is given, or leaves that to the cloud environment", () => {
  const authorization = (env) =>
    queryRequest({ CLOUDFLARE_ACCOUNT_ID: "account", ...env }, 1, 2).options.headers.Authorization;
  assert.equal(authorization({ CLOUDFLARE_LOGS_TOKEN: "made-up" }), "Bearer made-up");
  assert.equal(authorization({}), undefined);
  assert.throws(() => queryRequest({}, 1, 2), /CLOUDFLARE_ACCOUNT_ID/);
});
