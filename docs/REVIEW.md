# Review of the first version (2026-11-28)

The first version of the library was drafted by researcher agents (Claude
Sonnet) working only from manufacturers' own websites and government sites
(ENERGY STAR, CPSC). A second, independent pass by Claude Opus then opened
every URL cited in the files it reviewed and checked each entry. Reviewers
fixed problems directly in the files or deleted the entry.

## What was checked

For each reviewed file, every fact, consumable (filter or part), warranty
summary, task override, recall, model pattern and manual link was checked
for:

1. **Supported:** the cited page actually says it (numbers and part numbers
   exactly).
2. **Right domain and right page:** the URL is on the brand's own site (or
   a government site) and is about that product.
3. **Not copied:** the wording is our own. Sentences that followed the
   page's own sentence structure were rewritten.
4. **Not invented:** no guessed model numbers, part numbers, phone numbers
   or URLs.
5. **Template sense:** a task override really differs from the app's
   generic template; risky jobs are "Book a professional" reminders.
6. **Safety:** gas, alarm and generator guidance matches the maker and does
   not invite a homeowner into gas or electrical internals.

PDF manuals were never downloaded. A PDF link was checked only with a
request for its headers, and nothing was sourced from a PDF's contents.

## How much was reviewed

| Category | Reviewed / families | Rule |
|---|---|---|
| Smoke alarms | 6 / 6 | life-safety: all |
| Carbon monoxide alarms | 6 / 6 | life-safety: all |
| Tank water heaters | 6 / 6 | gas: all |
| Tankless water heaters | 9 / 9 | gas: all |
| Gas furnaces | 10 / 10 | gas: all |
| Boilers | 13 / 13 | gas: all |
| Generators | 7 / 7 | life-safety: all |
| Ranges, cooktops and wall ovens | 5 / 5 | gas: all |
| Clothes dryers | 8 / 8 | gas-capable: all (gas-related entries) |
| Dehumidifiers | 6 / 6 | sample (all, after the unverified sweep) |
| Window air conditioners | 4 / 4 | sample |
| Microwaves | 5 / 6 | sample |
| Range hoods | 4 / 5 | sample |
| Refrigerators | 5 / 8 | sample |
| Whole-house water filters | 4 / 6 | sample |
| Dishwashers | 4 / 9 | sample |
| Heat pump water heaters | 3 / 6 | sample |
| Garage door openers | 3 / 5 | sample |
| Toilets and fill valves | 3 / 5 | sample |
| Garbage disposals | 2 / 4 | sample |
| Thermostats | 4 / 10 | sample |
| Well pumps | 3 / 7 | sample |
| Water softeners | 3 / 8 | sample |
| Heat pumps | 4 / 12 | sample |
| Central air conditioners | 3 / 9 | sample |
| Washing machines | 3 / 10 | sample |
| Sump pumps | 2 / 8 | sample |

In total 135 of the 198 family files (68%) were reviewed, plus the brand file
of every reviewed family. Every category was sampled at 25% or more (the
target was 15%), and every gas and life-safety file was reviewed in full.

After the first review rounds showed that entries taken from search-result
snippets were often wrong, a final **sweep** opened every remaining entry
marked `unverified` in files no reviewer had seen. Each was confirmed (and
the flag cleared) or deleted. No unreviewed file now contains an unverified
fact, part number, task override or warranty summary; the only unverified
entries left anywhere are links to pages that block automated access, and a
few facts on reviewed files whose source pages block automated access (each
says so in its `note`).

## Results

| Batch | Entries checked | Fixed | Deleted | Left unverified |
|---|---|---|---|---|
| Water heaters | 117 | 24 | 4 | 0 |
| Gas furnaces, heat pumps, central AC | 69 | 28 | 1 | 0 |
| Alarms, laundry, plumbing | ~140 | ~60 | 7 | 4 |
| Boilers and generators | ~85 | 43 | 4 | 3 |
| Kitchen (ranges, hoods, microwaves, fridges, dishwashers) | 73 | 38 | 14 | 8 |
| Thermostats, wells, dehumidifiers, window AC, garage doors, toilets | ~50 | 26 | 4 | 6 |
| HVAC, boiler, thermostat and well additions | ~131 | 23 | 4 | 2 |
| Plumbing, laundry, kitchen and water-heater additions | 70 | 28 | 9 | 4 |
| Sweep of remaining unverified entries | 69 | 41 | 20 | 4 |
| Dryer files checked by the coordinator | 2 | 1 | 1 | 0 |
| **Total** | **~806** | **~312** | **68** | **31** |

About 39% of entries needed a fix and 8% were deleted. Most fixes were
rewording, not wrong facts.

## What the reviewers found

**Copied or too-close wording.** The most common problem. Drafts often
kept the source page's sentence order and phrasing while changing a few
words (filter intervals, warranty summaries, anode and relief valve advice,
installation bullet lists). All such sentences in reviewed files were
rewritten from scratch. No reviewed file now contains a sentence that tracks
its source.

**Search snippets treated as sources.** Researchers sometimes took numbers
from search-result summaries or from PDF manuals they had not opened, and
cited the manufacturer's page anyway. Examples: oil-change and service
intervals for several portable generators, filter part numbers for one
appliance brand whose site blocked access, dehumidifier and window AC filter
intervals, and gas-smell guidance attributed to range manuals that were never
read. Each was confirmed on an opened official page or deleted. Gas-smell
guidance on the range files now cites the CPSC's own page, labelled as
general CPSC advice.

**Invented details.** A small number of claims were not on any page: a
model-number decoding rule for one furnace brand, a model line with a
feature that does not exist, a claim that one smoke alarm model replaced
another, extra clauses padded onto true facts, and model "examples" that
were really series names. All were removed or corrected.

**Wrong page cited.** Several facts cited a sister page (another model, a
regional site, a page that redirects elsewhere, a dishwasher article cited
for a refrigerator). These were re-sourced to the right page or deleted.

**Template repeats.** Some task overrides only restated the app's generic
schedule. They were removed (the validator now warns about these). One
unverified override that would have halved how often a standby generator is
serviced was deleted.

**Safety.** No reviewed file asks a homeowner to work on gas or electrical
internals. Where a maker says a professional must do a job (for example
flushing some tankless heaters), the file now says "Book" rather than
softening it.

**Recalls.** CPSC recalls are linked on the Kidde hardwired smoke alarm
family and the Whynter dehumidifier family. A 2014 Nest Protect recall
applies only to the first generation and was left off the second-generation
families.

## Known limits

- 63 family files (non-life-safety categories only) were not reviewed. They
  were drafted under the same rules and passed the validator, but the review
  suggests roughly a third of their entries may need rewording. They are the
  first candidates for community review.
- Sites that block automated access (some large appliance makers, some
  CPSC pages, one alarm brand's support site) could not be checked by
  machine; entries relying on them are marked `unverified` with a note.
- Facts describe the pages as they were on 2026-11-28. The weekly link check
  catches pages that disappear, not pages that change.

## Second round: model-number patterns (2026-11-28)

Integration testing in the app showed that most families could only be
matched by brand, because 161 of 198 had no `model_patterns`. Researcher
agents added patterns from the makers' own pages, ENERGY STAR's open data
(which lists full model numbers by brand and product type) and CPSC recall
notices. An Opus review then checked **every changed file** (not a sample)
against its `pattern_sources`.

| Group | Confirmed patterns kept | Moved to unconfirmed | Deleted | Examples deleted or replaced |
|---|---|---|---|---|
| Water heaters | 21 (4 narrowed, 2 added) | 5 | 2 | 13 |
| Gas furnaces, central AC | 62 | 10 | 0 | 16 |
| Heat pumps, smoke and CO alarms | ~45 (Lennox and Bryant narrowed) | 5 | 4 | ~45 |
| Washers, dryers | 34 | 0 | 0 | 4 deleted, 6 added |
| Refrigerators, dishwashers | 110 (2 narrowed) | 3 | 1 | 1 deleted, 12 added |
| Boilers, thermostats, dehumidifiers, window AC | 20 (1 narrowed) | 5 | 0 | 11 |

Result: 80 families have confirmed patterns (up from 37) and 44 more have
only `unconfirmed_patterns`, which the app treats as a suggestion to confirm.

What the review caught:

- **Marketing names used as model numbers.** Noritz "EZ98" and Rinnai
  "RX199iN" are sales names; the rating plate says GQ-C2860WX-FF or
  REU-NB…FF-US. Patterns now match the plate form. Kidde "COB"/"COP" were
  series names, and Kidde's 900-xxxx numbers are part numbers, not models;
  both were replaced with the KN-… model numbers Kidde prints.
- **Patterns that caught other products.** A Nest pattern matched every
  Google device; a Carrier thermostat pattern matched a zoning panel; a
  Bosch dishwasher pattern was really Thermador; a Frigidaire refrigerator
  pattern matched upright freezers; Lennox heat pump patterns matched Lennox
  air conditioners. All were narrowed or moved to unconfirmed. libcheck now
  reports any two families of one brand whose patterns could match the same
  model number.
- **Invented or altered examples.** ENERGY STAR entries with their wildcard
  placeholders stripped, series codes presented as full model numbers, and
  two First Alert numbers that appear on no page were removed.
- **Brand-name collisions.** Two brands sharing an alias is now an error
  unless they are genuinely different companies printing the same name
  (`same_label_as`).

Process note: one reviewer (water heaters) read a few manufacturers' spec
sheet PDFs to confirm rating-plate model numbers, against the project rule
that PDFs are linked, never downloaded. Only model numbers (facts) were taken
from them and nothing from the PDFs is stored here; the other reviewers were
reminded of the rule and confirmed no PDFs were fetched.
