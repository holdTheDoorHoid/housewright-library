# Contributing

Thank you for helping. Most contributions are one small text file: a new
model family, a missing filter part number, a fixed link. You do not need to
be a programmer.

## The copyright rules (please read)

Manufacturers' manuals and web pages are copyrighted. This library is only
legal and useful if it stays clean, so:

1. **Never copy text.** Do not paste sentences from a manual, a product page
   or anywhere else, and do not "lightly reword" them. Read the page, close
   it, and write the fact in your own short words. Numbers, sizes and part
   numbers are facts and may be copied exactly.
2. **Never add files from a manufacturer.** No PDFs, images, diagrams or
   scans. Link to the official page instead.
3. **Cite the manufacturer.** Every fact needs a `source` link on the
   brand's own website (listed in its brand file under `domains`) or on a
   government site such as ENERGY STAR or CPSC. Retailers, parts shops,
   forums, videos and review sites are not accepted as sources, even when
   they are right.
4. **Never guess.** No made-up model numbers, part numbers, phone numbers or
   links. If you are not sure, leave it out, or add it with
   `unverified = true` and a `note` saying what is uncertain.

By contributing you agree that your contribution is licensed under CC BY 4.0
(data and docs) or AGPL-3.0-only (code in `tools/`).

## Adding a model family

1. Find the brand in `brands/`. If it is missing, add it (see below).
2. Find the kind of appliance in `categories/` and check the brand is in its
   `brands` list; add it if not (most common brands first).
3. Create `families/<brand-id>/<family-id>.toml`. Copy an existing family of
   the same kind as a starting point and replace **everything** in it. The
   fields are explained in [FORMAT.md](FORMAT.md).
4. Add at least one `[[manuals]]` link to the official manual or support
   page, and list every URL you used under `[[sources]]` with today's date as
   `checked`.
5. Add facts only where you can point at the page that says so.
6. Run `cargo run -p libcheck` and fix anything it reports, then regenerate
   the table with `cargo run -p libcheck -- --coverage > COVERAGE.md`.
7. Open a pull request. Say which pages you used.

### Model number patterns

`model_patterns` help the app recognise a family from the label. `#` is a
digit, `@` a letter, `?` either, `*` any run of letters and digits. Only add
a pattern when the manufacturer shows how its model numbers are built (a
"how to read your model number" page) or when several real model numbers on
its pages share it. Put the real numbers you saw in `model_examples`; the
validator checks that each example matches a pattern.

### Task overrides

Only add a `[[tasks]]` entry when the manufacturer's advice differs from
Housewright's generic template (for example a different filter interval) or
adds something the template lacks. Use the template's task `key` (listed in
`reference/templates.toml`) to change only what differs. Jobs that are risky
for a homeowner (gas, electrical internals, springs) are reminders to book a
professional, never instructions.

## Adding a brand

Create `brands/<brand-id>.toml` with the brand's official `domains`, website,
support page and, if it has one, the page where owners look up a manual by
model number. In `aliases`, add the spellings printed on rating labels
(for example `"A. O. SMITH"`), so the app can match a photographed label.

## Reviewing a pull request

Reviewers open each `source` and check that:

- the page is on the brand's domain or a government domain,
- it actually says what the fact claims,
- the wording is not lifted from it (search a distinctive phrase if in
  doubt), and
- any part number or model number appears on it exactly.

Life-safety categories (gas appliances, smoke and CO alarms, generators) are
reviewed fact by fact.

## Fixing a dead link

The weekly link check lists dead links. Find the new official page, update
the URL and its `checked` date, and confirm the facts still hold. If the page
is gone for good, remove the facts that relied on it or mark them
`unverified = true`.
