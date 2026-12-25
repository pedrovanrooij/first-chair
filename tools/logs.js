// Reads First Chair's logs from Cloudflare and reports anything that needs attention.
// Usage: npm run logs [-- <hours>]. docs/setup.md explains the access it needs.
import { pathToFileURL } from "node:url";

const WORKER = "first-chair";
const HALF_HOUR = 30 * 60_000;
const TIME_TO_FINISH = 15 * 60_000;
const MOST_EVENTS = 2000;

// Every other event is a problem, so a new error is noticed even if nobody lists it.
const HEALTHY = new Set(["snow_report", "light_switched", "light_unchanged", "outside_window"]);
const REACHED_THE_LIGHT = /^(light_|tplink_|secret_missing$)/;

const mountain = (options) => new Intl.DateTimeFormat("en-US", {
  timeZone: "America/Denver", hour: "numeric", minute: "2-digit", ...options,
});
const day = mountain({ month: "short", day: "numeric" });
const clock = mountain({ hour: "2-digit", hourCycle: "h23" });
const show = (time) => day.format(time).replace(/\s/g, " ");
const times = (count, thing) => `${count} ${thing}${count === 1 ? "" : "s"}`;

/** Turns one of Cloudflare's log lines into one of our events, or null if it is neither. */
export function parseEvent({ timestamp, source, $metadata }) {
  const message = source?.message ?? $metadata?.message;
  for (const candidate of [source, message]) {
    let details = candidate;
    if (typeof candidate === "string") {
      try {
        details = JSON.parse(candidate);
      } catch {
        continue;
      }
    }
    if (typeof details?.event === "string") return { time: timestamp, ...details };
  }
  if ($metadata?.level !== "error") return null;
  return { time: timestamp, event: "uncaught_error", message: String(message) };
}

/** The checks that should have finished: every half hour from 4 AM to 5 PM Mountain Time. */
function expectedChecks(from, now) {
  const checks = [];
  const first = Math.ceil(from / HALF_HOUR) * HALF_HOUR;
  for (let time = first; time <= now - TIME_TO_FINISH; time += HALF_HOUR) {
    const local = clock.format(time);
    if (local >= "04:00" && local <= "17:00") checks.push(time);
  }
  return checks;
}

/** Describes everything that went wrong between `from` and `now`, one line for each problem. */
export function findProblems(events, from, now) {
  const problems = [];
  const errors = Object.groupBy(events.filter(({ event }) => !HEALTHY.has(event)),
    ({ event }) => event);
  for (const [name, found] of Object.entries(errors)) {
    const { time, event, ...details } = found.reduce((a, b) => (a.time > b.time ? a : b));
    problems.push(`${name}, ${times(found.length, "time")}, last on ${show(time)}: ` +
      JSON.stringify(details));
  }

  const missing = [];
  const stopped = [];
  for (const check of expectedChecks(from, now)) {
    const during = events.filter(({ time }) => time >= check && time < check + HALF_HOUR);
    if (during.length === 0) missing.push(check);
    else if (!during.some(({ event }) => REACHED_THE_LIGHT.test(event))) stopped.push(check);
  }
  if (missing.length) {
    problems.push(`${times(missing.length, "check")} did not run, last on ${show(missing.at(-1))}`);
  }
  if (stopped.length) {
    problems.push(`${times(stopped.length, "check")} stopped before reaching the light, ` +
      `last on ${show(stopped.at(-1))}`);
  }
  return problems;
}

async function readEvents(from, to) {
  const { CLOUDFLARE_ACCOUNT_ID: account, CLOUDFLARE_LOGS_TOKEN: token } = process.env;
  if (!account || !token) {
    throw new Error("Set CLOUDFLARE_ACCOUNT_ID and CLOUDFLARE_LOGS_TOKEN (docs/setup.md, step 5)");
  }
  const response = await fetch(
    `https://api.cloudflare.com/client/v4/accounts/${account}/workers/observability/telemetry/query`,
    {
      method: "POST",
      headers: { Authorization: `Bearer ${token}`, "Content-Type": "application/json" },
      body: JSON.stringify({
        queryId: "first-chair-logs",
        dry: true, // Don't save the query in the account.
        view: "events",
        limit: MOST_EVENTS,
        timeframe: { from, to },
        parameters: {
          datasets: ["cloudflare-workers"],
          filters: [{ key: "$metadata.service", operation: "eq", type: "string", value: WORKER }],
        },
      }),
      signal: AbortSignal.timeout(30_000),
    },
  );
  const answer = await response.json().catch(() => ({}));
  if (!response.ok || !answer.success) {
    throw new Error(`Cloudflare refused: HTTP ${response.status} ${JSON.stringify(answer.errors)}`);
  }
  const lines = answer.result?.events?.events;
  if (!Array.isArray(lines)) throw new Error("Cloudflare's answer has no list of events");
  if (lines.length >= MOST_EVENTS) throw new Error("Too many log lines. Ask for fewer hours");
  return lines.map(parseEvent).filter(Boolean).sort((a, b) => a.time - b.time);
}

async function main() {
  const hours = Number(process.argv[2] ?? 24);
  // Cloudflare keeps logs for at most 7 days.
  if (!(hours > 0 && hours <= 168)) throw new Error("Hours must be between 0 and 168");
  const now = Date.now();
  const from = now - hours * 3_600_000;
  const events = await readEvents(from, now);
  for (const { time, event, ...details } of events) {
    if (event !== "outside_window") console.log(show(time), event, JSON.stringify(details));
  }
  const problems = findProblems(events, from, now);
  console.log(problems.length ? `\nProblems:\n- ${problems.join("\n- ")}` : "\nNo problems found.");
  if (problems.length) process.exitCode = 1;
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? "").href) {
  main().catch((error) => {
    console.error(error.message);
    process.exitCode = 2;
  });
}
