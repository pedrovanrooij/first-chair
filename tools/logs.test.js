import assert from "node:assert/strict";
import { test } from "node:test";
import { findProblems, parseEvent } from "./logs.js";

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

test("no checks are expected at night, in winter or summer", () => {
  for (const [last, night] of [
    ["2026-12-25T17:00:00-07:00", "2026-12-26T03:59:00-07:00"],
    ["2027-07-01T17:00:00-06:00", "2027-07-02T03:59:00-06:00"],
  ]) {
    assert.deepEqual(findProblems(checks(last), at(last), at(night)), []);
    assert.equal(findProblems([], at(last), at(night)).length, 1);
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
