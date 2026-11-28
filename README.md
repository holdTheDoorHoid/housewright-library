# Housewright appliance library

A free, open list of common US home appliances — water heaters, furnaces,
dishwashers, smoke alarms and about twenty other kinds — with, for each brand
and model family:

- **where the official manual and support pages are** (links to the
  manufacturer's own website),
- **how to recognise it** from the brand name and model number printed on its
  label,
- **maintenance facts written in our own words**: how often to change a
  filter, which filter part number fits, what the warranty asks of you, where
  the manufacturer's advice differs from the usual, and
- **a source link for every fact**, so anyone can check it.

It is the data behind [Housewright](https://github.com/holdTheDoorHoid/housewright),
a local-first home maintenance app, but anyone may use it.

## What is (and is not) in here

The library stores **links and facts, never manuals.** Manuals are the
manufacturers' copyrighted work, so we do not copy their text, PDFs or
pictures. When you add an appliance in Housewright, the app follows the link
and downloads the official manual straight from the manufacturer onto your own
device.

Facts such as "replace this filter every six months" or "the filter part
number is X" are written fresh by contributors, in plain language, with a link
to the manufacturer page (or ENERGY STAR / CPSC page) where they can be
checked. Anything we could not confirm is marked `unverified = true`.

This is not professional advice. Always follow the label and manual on your
own appliance, and hire a qualified technician for gas, electrical and other
risky work.

## How it is organised

```
categories/   one file per kind of appliance, and which brands we cover
brands/       one file per brand: label spellings, official sites, support
families/     families/<brand>/<family>.toml: one model family (product line)
reference/    ids mirrored from the app, and the shared allowed domains
tools/        libcheck, the validator (Rust)
```

- [FORMAT.md](FORMAT.md) — the file format, field by field.
- [CONTRIBUTING.md](CONTRIBUTING.md) — how to add a brand or family, and the
  copyright rules.
- [COVERAGE.md](COVERAGE.md) — what is covered so far and what still needs
  checking.
- [docs/REVIEW.md](docs/REVIEW.md) — results of the accuracy and copyright
  review of the first version.

## Checking the files

You need [Rust](https://rustup.rs). From this folder:

```
cargo run -p libcheck                 # check every file
cargo run -p libcheck -- --coverage   # print the coverage table
cargo run -p libcheck -- --links      # re-check every link (slow and polite)
```

Every pull request is checked automatically, and the links are re-checked
weekly.

## Licence

There are two licences, one for the data and one for the tool:

- **The data** (everything under `categories/`, `brands/`, `families/`,
  `reference/`, and the documentation) is licensed under
  [Creative Commons Attribution 4.0 International (CC BY 4.0)](LICENSE). You
  may use, share and adapt it, including commercially, as long as you credit
  "Housewright appliance library contributors" and link to this repository.
- **The validator code** in `tools/libcheck/` is licensed under the
  [GNU Affero General Public License v3.0 only](tools/libcheck/LICENSE).

Brand names and trademarks belong to their owners and are used only to
identify their products. The manuals and pages we link to remain the property
of their publishers; we do not license them, and the licence above does not
cover them.
