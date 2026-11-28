# Using the library from an app

Suggestions for how Housewright (or any other app) can consume this library.
None of this is implemented in the app yet.

## Ship a snapshot, update in the background

- Bundle a release of the library (a tagged commit) with the app, the same
  way the app bundles its generic templates today. The whole library is a few
  hundred small TOML files, well under a megabyte; it can be packed into one
  file at build time.
- Optionally let the user fetch a newer snapshot from a GitHub release. Never
  fetch on every launch, never send anything about the user's home in the
  request: the request is the same for everyone.
- Run the same checks as `libcheck` when loading (or trust a release that CI
  validated) and skip any file that fails, rather than refusing to start.

## Matching a label

1. OCR the rating plate. Normalise the brand text (uppercase, letters and
   digits only) and compare it with each brand's normalised `name` and
   `aliases`. Show the top matches; let the person confirm. Some names
   belong to two companies (American Standard toilets and American
   Standard HVAC, Bosch appliances and Bosch heating, Kohler plumbing and
   Kohler generators), so narrow by the category being added first.
2. With a confirmed brand, normalise the model number the same way
   (uppercase, drop spaces, `-`, `/`, `.`) and test it against every
   `model_patterns` entry of that brand's families, in the category the
   person is adding (if known). `#` digit, `@` letter, `?` either, `*` any
   run. The `pattern_matches` function in `tools/libcheck/src/check.rs` is the
   reference implementation.
3. If several families match, prefer the longest literal prefix; if none
   match, offer the brand's families in that category by name, plus "none of
   these" (which falls back to the generic template).

## Building the item's template

- `extends` (or the category's `template`) names the app's generic template.
- Each `[[tasks]]` entry with a parent key is a partial override: copy the
  parent task, replace only the fields given. A new key is a full task.
- Set the displayed `source` of overridden tasks to "manufacturer guidance
  (<brand name>)" and keep the URL as a link the person can open.
- Offer `[[consumables]]` as item fields (for example `filter_part` on a
  refrigerator) pre-filled, and show `replace_every` beside the task named in
  `for_task`.
- Show `[[facts]]` and `[warranty]` on the item page as "From the
  manufacturer", each with its source link.
- Entries with `unverified = true`: either hide them or show them with a
  clear "not confirmed" marker. Never use an unverified task override to
  change a life-safety schedule.

## Fetching the manual onto the device

- When an item is created from a family, offer to save the manual. Use the
  family's `[[manuals]]` in this order: `manual-pdf`, `product-page`,
  `support-page`, `manual-search`, then the brand's `manual_search_url`.
- Only a `manual-pdf` link can be downloaded directly. For the others, open
  the official page in the browser (or an in-app web view) with the model
  number ready to paste, and let the person save the PDF into the item's
  attachments. This keeps the download a personal act on the person's own
  device, from the manufacturer, which is the whole point of the copyright
  model.
- Store the downloaded file only on the device (and in the person's own
  encrypted sync, if they use it). Never upload it anywhere shared.
- Identify the app honestly in the request (a generic User-Agent, no
  account or home information).

## Recalls

Show `[[recalls]]` prominently when an item's family has any, with the CPSC
link, and suggest the person checks their exact model on the recall page.
A future version could check the person's model number against the recall
notice's model list.

## Keeping it fresh

- The weekly link check in this repository reports dead links; the app
  should tolerate a dead manual link (fall back to the brand's manual search).
- Each source has a `checked` date; the app can show "checked <month year>"
  next to facts so people can judge freshness.
