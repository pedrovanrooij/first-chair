---
name: onboard-resort
description: Add a ski resort to First Chair, from its snow report link to an open pull request. Use when asked to add, onboard, track or repair a resort.
---

# Onboard a resort

You need the link to the resort's snow report. If it is missing, ask for it. Each resort is one pull
request.

**Not ready yet:** the shared reading type and resort interface arrive with the first resort (step 2
of the plan). Whoever adds that resort designs them with an ADR and updates steps 4 to 6 here with the
real names. After that, delete this paragraph.

1. **Check we may read it.** Look at the site's `robots.txt` and terms. If they forbid automated
   access, or the site blocks it, stop and tell the person. Do not work around a block.
2. **Find the best source.** Prefer a JSON feed that the page itself loads over the page's HTML. It
   changes less and is faster to read. The Worker cannot run the page's JavaScript.
3. **Identify the reading.** Find new snow in the last 24 hours, its unit, and when the report was
   updated. If any is unclear, ask. Do not guess between 24-hour, overnight and season totals.
4. **Save a sample.** Store the response, trimmed to what matters, in `crates/resorts/tests/samples/`.
   Remove cookies, keys and personal data.
5. **Write failing tests, then commit them.** Cover the saved sample with the exact snowfall and update
   time, a day with no new snow, a missing value, a changed page layout, and an out-of-date report. All but
   the first two must return an error, never zero inches.
6. **Write the module** in `crates/resorts/src/`, one file named after the resort. Convert to inches
   there. It parses text and never sends requests.
7. **Compare with the live page.** Fetch it now, run the module on it, and check the number against
   what the page shows a visitor.
8. **Run `scripts/check.sh`** and open a pull request. Include the link, the live number you compared,
   when you compared it, and the check output.
