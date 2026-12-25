---
name: onboard-resort
description: Add a ski resort to First Chair, from its snow report link to an open pull request. Use when asked to add, onboard, track or repair a resort.
---

# Onboard a resort

You need the link to the resort's snow report, and how many inches should turn the light on. If either is
missing, ask for it. Each resort is one pull
request.

Use `crates/resorts/src/brundage.rs` and its tests as the example. ADR 0005 explains the design.

1. **Check we may read it.** Look at the site's `robots.txt` and terms. If they forbid automated
   access, or the site blocks it, stop and tell the person. Do not work around a block.
2. **Find the best source.** Prefer a JSON feed that the page itself loads over the page's HTML. It
   changes less and is faster to read. The Worker cannot run the page's JavaScript.
3. **Identify the reading.** Find new snow, its unit, the period it covers, and when the report was last
   updated. If the page has several locations or periods, ask which one to use. Do not
   guess.
4. **Save a sample.** Store the response, trimmed to the parts you read plus anything easily confused
   with them, in `crates/resorts/tests/samples/<id>-<date>.html`. Remove cookies, keys and personal data.
5. **Write failing tests, then commit them** in `crates/resorts/tests/<id>.rs`. Cover the saved sample
   with its exact snowfall and update time, a snowy day, a missing value, values you don't understand, a
   changed layout, and other numbers on the page that must not be used. Problems must return a
   `ReadError`, never zero inches.
6. **Write the reader** in `crates/resorts/src/<id>.rs`: a `RESORT` value and a `read` function that
   returns a `Reading`. Add it to `RESORTS` in `lib.rs`. Use the helpers in `text.rs`. It parses text
   and never sends requests. Add its `TPLINK_DEVICE_ID_<RESORT>` secret to `secrets.required` in
   `wrangler.jsonc`, and that secret and its `SNOW_THRESHOLD_INCHES_<RESORT>` variable to `docs/setup.md`.
7. **Compare with the live page.** Run `cargo run -p first-chair-resorts --example read -- <id> <file>`
   on a page you just downloaded, and check the result against what the page shows a visitor.
8. **Run `scripts/check.sh`** and open a pull request. Include the link, the live number you compared,
   when you compared it, and the check output. Say that the new secret and the threshold must be set in
   Cloudflare before merging.
