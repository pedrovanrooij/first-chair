// Reads First Chair's logs from Cloudflare and reports anything that needs attention.
// docs/claude-setup.md explains the access it needs.
import { pathToFileURL } from "node:url";
import { parseArgs } from "node:util";

const USAGE = `Usage: npm run logs -- [--all] [hours]
  hours   how far to look back, up to 168 (24 if left out)
  --all   print every log line as JSON, with everything Cloudflare records`;

const WORKER = "first-chair";
const HALF_HOUR = 30 * 60_000;
const TIME_TO_FINISH = 15 * 60_000;
const MOST_LINES = 2000;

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

/** The runs that should have finished: every half hour from 4 AM to 5 PM Mountain Time, and 6 PM. */
function expectedChecks(from, now) {
  const checks = [];
  const first = Math.ceil(from / HALF_HOUR) * HALF_HOUR;
  for (let time = first; time <= now - TIME_TO_FINISH; time += HALF_HOUR) {
    const local = clock.format(time);
    if ((local >= "04:00" && local <= "17:00") || local === "18:00") checks.push(time);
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

/** Reads the command line. */
export function parseArguments(args) {
  let parsed;
  try {
    parsed = parseArgs({ args, options: { all: { type: "boolean" } }, allowPositionals: true });
  } catch (error) {
    throw new Error(`${error.message}\n${USAGE}`);
  }
  const { values: { all = false }, positionals } = parsed;
  // Cloudflare keeps logs for at most 7 days.
  const hours = Number(positionals[0] ?? 24);
  if (positionals.length > 1 || !(hours > 0 && hours <= 168)) throw new Error(USAGE);
  return { hours, all };
}

/** The request for this Worker's log lines. */
export function queryRequest({ CLOUDFLARE_ACCOUNT_ID, CLOUDFLARE_LOGS_TOKEN }, from, to) {
  if (!CLOUDFLARE_ACCOUNT_ID) {
    throw new Error("CLOUDFLARE_ACCOUNT_ID is not set (docs/claude-setup.md, step 3)");
  }
  const headers = { "Content-Type": "application/json" };
  // In Claude's cloud environment the token is a network secret, which is added on the way out.
  if (CLOUDFLARE_LOGS_TOKEN) headers.Authorization = `Bearer ${CLOUDFLARE_LOGS_TOKEN}`;
  return {
    url: `https://api.cloudflare.com/client/v4/accounts/${CLOUDFLARE_ACCOUNT_ID}` +
      "/workers/observability/telemetry/query",
    options: {
      method: "POST",
      headers,
      body: JSON.stringify({
        queryId: "first-chair-logs",
        dry: true, // Don't save the query in the account.
        view: "events",
        limit: MOST_LINES,
        timeframe: { from, to },
        parameters: {
          datasets: ["cloudflare-workers"],
          filters: [{ key: "$metadata.service", operation: "eq", type: "string", value: WORKER }],
        },
      }),
      signal: AbortSignal.timeout(30_000),
    },
  };
}

async function readLines(from, to) {
  const { url, options } = queryRequest(process.env, from, to);
  const response = await fetch(url, options).catch((error) => {
    throw new Error(`Can't reach api.cloudflare.com: ${error.cause?.message ?? error.message}`);
  });
  const answer = await response.json().catch(() => ({}));
  if (!response.ok || !answer.success) {
    throw new Error(`Refused: HTTP ${response.status} ${JSON.stringify(answer.errors ?? "")}. ` +
      "Check the token (docs/claude-setup.md, step 3)");
  }
  const lines = answer.result?.events?.events;
  if (!Array.isArray(lines)) throw new Error("Cloudflare's answer has no list of events");
  if (lines.length >= MOST_LINES) throw new Error("Too many log lines. Ask for fewer hours");
  return lines.sort((a, b) => a.timestamp - b.timestamp);
}

async function main() {
  const { hours, all } = parseArguments(process.argv.slice(2));
  const now = Date.now();
  const from = now - hours * 3_600_000;
  const lines = await readLines(from, now);
  const events = lines.map(parseEvent).filter(Boolean);
  if (all) {
    for (const line of lines) console.log(JSON.stringify(line));
  } else {
    for (const { time, event, ...details } of events) {
      if (event !== "outside_window") console.log(show(time), event, JSON.stringify(details));
    }
  }
  const problems = findProblems(events, from, now);
  // Keep the summary apart, so that `--all` output stays pure JSON.
  const summary = problems.length ? `Problems:\n- ${problems.join("\n- ")}` : "No problems found.";
  (all ? console.error : console.log)(`\n${summary}`);
  if (problems.length) process.exitCode = 1;
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? "").href) {
  main().catch((error) => {
    console.error(error.message);
    process.exitCode = 2;
  });
}
