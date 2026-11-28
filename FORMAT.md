# Library format (version 1)

Everything in this repository is plain [TOML](https://toml.io) text. There are
four kinds of file:

| Path | What it is |
|---|---|
| `categories/<category-id>.toml` | One kind of appliance (tank water heaters, dishwashers...): which Housewright template it maps to and which brands we cover. |
| `brands/<brand-id>.toml` | A manufacturer brand: names as printed on labels, official websites and support pages. |
| `families/<brand-id>/<family-id>.toml` | A model family (a product line or series): how to recognise its model numbers, links to the official manual pages, and maintenance facts in our own words. |
| `reference/templates.toml` | The ids and task/field keys of the Housewright app's generic templates (mirrored from the app so `extends` can be checked). |
| `reference/domains.toml` | Domains every file may cite (ENERGY STAR, CPSC...). |

`tools/libcheck` checks all of it: run `cargo run -p libcheck` from the repo
root. A file that fails the check cannot be merged.

## The copyright rules (read these first)

1. **Links, not copies.** We store links to the manufacturer's own manual and
   support pages. Never put manual text, PDFs, images or diagrams in this
   repository.
2. **Facts in our own words.** A maintenance fact (an interval, a filter size,
   a part number, the gist of a procedure) is written fresh, in plain
   language. Do not paste or lightly reword sentences from a manual or a web
   page. If you would need quotation marks, rewrite it.
3. **Every fact has a source.** Each fact, consumable, task override, warranty
   summary and manual link carries a `source` URL, and that URL must be on the
   brand's own domains (listed in its brand file) or on a shared domain in
   `reference/domains.toml` (government sources such as ENERGY STAR and CPSC).
   Retailers, forums, parts shops and review sites are not sources.
4. **Never invent.** No guessed model numbers, part numbers or URLs. If you
   could not confirm something on the cited page, either leave it out or set
   `unverified = true` and say why in `note`.

## Ids and common rules

- Ids are lowercase letters, digits and hyphens (`a-z`, `0-9`, `-`), start
  with a letter or digit, no double or trailing hyphens, at most 64 characters, and equal the file name without
  `.toml`.
- Family ids are unique within their brand; the full id of a family is
  `<brand-id>/<family-id>` (for example `rheem/performance-platinum-gas`).
- Every file starts with `format = 1`.
- URLs are `https://` (plain `http://` is refused), with no tracking
  parameters (`utm_*`, `gclid`, ...) and no personal data.
- Dates are TOML dates: `checked = 2026-11-28`.
- Text fields are one line, plain text, no Markdown, no URLs (URLs go in
  `url` / `source`).
- `unverified = true` and `note = "..."` may be added to any fact, consumable,
  task, manual, recall, source or warranty block, and to the family itself (use that for doubtful model patterns). Unverified entries are
  kept so someone can confirm them later, and are counted in `COVERAGE.md`;
  the app should show them with a "not confirmed" marker or skip them.

## `categories/<id>.toml`

```toml
format = 1
id = "water-heater-tank"
name = "Tank water heaters"
template = "water-heater"      # generic template id in reference/templates.toml; omit if the app has none yet
life_safety = true             # gas or life-safety equipment: reviewed in full
brands = ["rheem", "ao-smith", "bradford-white"]   # brand ids covered, most common first
why_brands = "One or two sentences on why these brands were picked."
why_brands_source = "https://www.energystar.gov/..."   # optional; any public source is fine here
```

The `brands` list says which brand/category pairs we cover. Every family's
`brand` must be in its category's list, and every listed brand needs a brand
file. A listed brand with no families yet is reported as a gap.

## `brands/<id>.toml`

```toml
format = 1
id = "rheem"
name = "Rheem"                                 # how the brand writes its own name
aliases = ["RHEEM", "Rheem Manufacturing Company"]   # other spellings, incl. as printed on rating labels
parent = "Paloma Rheem Holdings"               # optional: owning company
same_label_as = ["other-brand-id"]            # optional: a DIFFERENT company whose products carry the same printed name
domains = ["rheem.com", "myrheem.com"]         # official domains; subdomains are included automatically
website = "https://www.rheem.com/"
support_url = "https://www.rheem.com/support/"           # contact / support page
manual_search_url = "https://www.rheem.com/documents/"   # optional: where owners look up a manual by model
phone = "+1-800-555-0100"                      # optional: official US support line, E.164-ish with dashes
note = "..."                                   # optional

[[sources]]
url = "https://www.rheem.com/support/"
checked = 2026-11-28
```

Brand matching (for reading labels): the app should compare a normalised
label string (uppercase, letters and digits only) with the normalised `name`
and each alias. Put the exact spelling printed on rating plates in `aliases`
when it differs from the marketing name (for example `"A. O. SMITH"`).

No two brands may share a name or alias (the check refuses it), except when
two different companies really print the same name on their products, such as
American Standard toilets and American Standard HVAC, Bosch appliances and
Bosch heating, or Kohler plumbing and Kohler generators. Then each brand lists
the other in `same_label_as`, and the app tells them apart by the category
being added. Do not add a parent company name as an alias of a sub-brand when
the parent sells under its own name too (for example `Electrolux` on
Frigidaire).

`domains` is the allow-list for every URL in that brand's files. A brand owned
by another company may list the parent's domain when the parent hosts the
manuals (for example a brand whose manuals live on its parent's site).

## `families/<brand-id>/<family-id>.toml`

```toml
format = 1
id = "performance-platinum-gas"
brand = "rheem"                  # must match the folder name
name = "Performance Platinum gas tank water heaters"
category = "water-heater-tank"   # a category id
extends = "water-heater"         # generic template; defaults to the category's template, must exist in reference/templates.toml
fuel = ["gas"]                   # optional: gas | propane | electric | oil | battery | hardwired | manual
status = "current"               # current | discontinued | unknown
years = "2019-"                  # optional, free text: "2015-2020", "2019-", "c. 2010"
model_patterns = ["XG##T##HE##U#", "PROG##-##N RH67"]
unconfirmed_patterns = ["XE##T##*"]  # optional: patterns that look right but no official page fully confirms
pattern_sources = ["https://www.rheem.com/..."]  # pages that show the model numbers or explain them (listed in [[sources]])
model_examples = ["XG50T12HE40U0"]   # optional: real model numbers seen on the cited page
description = "One line in our own words."   # optional

[[manuals]]
kind = "product-page"            # manual-search | product-page | support-page | manual-pdf | parts-page
title = "Product page with documents tab"
url = "https://www.rheem.com/product/..."
source = "https://www.rheem.com/product/..."   # where the link was found (often the same page)

[[facts]]
topic = "clearance"              # short lowercase word or two: clearance | installation | filter | care | safety | ...
text = "Keep at least 2 inches between the heater and combustible materials on the sides."
source = "https://www.rheem.com/..."

[[consumables]]
name = "Anode rod"
part = "SP11528"                 # optional: manufacturer part number exactly as published
alternates = ["SP11529"]         # optional: other official part numbers for the same item (superseded or equivalent)
size = "16x25x1"                 # optional: a size instead of / as well as a part number
replace_every = "3 years"        # optional: N unit, same syntax as app intervals
for_task = "anode"               # optional: the template task this consumable is used in
source = "https://www.rheem.com/..."

[[tasks]]                        # task overrides; see below
key = "flush"
schedule = { kind = "fixed", every = "6 months" }
note = "The maker asks for twice-yearly flushing in hard-water areas."
source = "https://www.rheem.com/..."

[warranty]
summary = "Six years on the tank and parts for the original owner."
length = "6 years"               # optional: the headline term
source = "https://www.rheem.com/warranty/"

[[recalls]]                      # optional: official recall notices only
title = "Short neutral description"
date = 2024-05-02
url = "https://www.cpsc.gov/Recalls/2024/..."

[[sources]]                      # every URL used in source / url above, with when it was checked
url = "https://www.rheem.com/product/..."
title = "Product page"           # optional
checked = 2026-11-28
```

### Model patterns

`model_patterns` let the app recognise a family from a model number read off a
label. Matching is case-insensitive and ignores spaces, hyphens, slashes and
dots on both sides. In a pattern:

| Symbol | Matches |
|---|---|
| `#` | one digit |
| `@` | one letter |
| `?` | one letter or digit |
| `*` | any run of letters and digits (including none) |
| anything else | itself |

A pattern matches the **whole** model number, so use a trailing `*` for a
prefix: `"WRF5##*"`. Patterns must start with at least two literal characters
(so `"*"` or `"#*"` are refused): they would match everything. Only write a
pattern that the cited pages support (a model-number decoder, or several real
model numbers that share it); put examples you saw in `model_examples`. If you
only know a series name and not how its numbers look, leave `model_patterns`
empty.

Rules the check enforces:

- Every `model_examples` entry must match one of the family's patterns, and
  must be a full model number as printed on a rating plate, not a series name
  (`COB` is a series; `KN-COB-B-LPM` is a model).
- A family with patterns should have examples (a warning otherwise).
- A pattern with fewer than four characters (letters, digits, `#`, `@`, `?`) before a `*` is reported as
  very broad.
- If an example matches another family's pattern of the same brand, the
  patterns overlap and one of them must be narrowed (a warning).
- Two families of the same brand must not have patterns that could both match
  one model number (a confirmed pattern is compared with the other family's
  confirmed and unconfirmed patterns; a warning).

`unconfirmed_patterns` holds patterns that fit the model numbers seen on
official pages but are not spelled out by the maker, or rest on only one or
two examples. They follow the same syntax. The app should treat a match on
one as a suggestion for the person to confirm, never as certain.

### Task overrides

`[[tasks]]` entries use the app's task format
([templates/README.md in the app repo](https://github.com/holdTheDoorHoid/housewright/blob/main/templates/README.md)), with two differences: `source` is the
URL of the manufacturer page the guidance comes from, and there may be a
`note`. When the app builds a model template it sets the task's displayed
source to "manufacturer guidance (Brand)" and keeps the URL as a link.

- If `key` is one of the parent template's task keys (see
  `reference/templates.toml`), the entry is a **partial override**: give only
  what differs (`schedule`, `steps`, `minutes`, `why`, `title`, `priority`,
  `window`). The app fills everything else from the parent.
  A `usage` schedule may override a fixed or usage one when the maker gives a
  count with a time cap, for example `{ kind = "usage", meter = "loads",
  threshold = 30.0, or_every = "1 month" }` for "every 30 loads or monthly,
  whichever comes first"; the meter must be one of the parent's `meters`.
- If `key` is new, it is a **new task** and needs `title`, `priority`,
  `schedule`, `minutes`, `steps` (3 to 7) and `why` (at most 200 characters),
  following the app's quality rules: the safety step first, and jobs that are
  risky for a non-professional start with "Book".

Only add an override where the manufacturer's guidance actually differs from
the generic template, or adds a task the template lacks. Steps are our own
short sentences, not the manual's.

### What makes a good fact

- One line, at most 300 characters, specific and useful to a homeowner:
  intervals, sizes, part numbers, what a light code means, a clearance, what
  the warranty requires (for example "keep receipts for yearly service").
- Paraphrased. Change the structure, not just a few words. Numbers and part
  numbers are facts and may be copied exactly.
- Traceable: someone opening `source` can find the same fact there.

## `reference/domains.toml`

```toml
format = 1
shared = ["energystar.gov", "cpsc.gov", "saferproducts.gov"]
```

Any file may cite these. Add a domain here only for government or standards
bodies, never for retailers.

## Versioning

`format = 1` is this document. A breaking change bumps the number and
`libcheck` will accept both while files are migrated.
