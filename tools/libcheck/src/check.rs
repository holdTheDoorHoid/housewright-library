//! Loading and validating the library (see FORMAT.md).

use crate::model::*;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};

pub struct Library {
    pub templates: BTreeMap<String, TemplateRef>,
    pub shared_domains: Vec<String>,
    pub categories: BTreeMap<String, Category>,
    pub brands: BTreeMap<String, Brand>,
    /// Keyed by (brand id, family id).
    pub families: BTreeMap<(String, String), Family>,
}

#[derive(Default)]
pub struct Report {
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

impl Report {
    fn err(&mut self, file: &Path, msg: impl AsRef<str>) {
        self.errors.push(format!("{}: {}", file.display(), msg.as_ref()));
    }
    fn warn(&mut self, file: &Path, msg: impl AsRef<str>) {
        self.warnings.push(format!("{}: {}", file.display(), msg.as_ref()));
    }
}

const STATUSES: &[&str] = &["current", "discontinued", "unknown"];
const FUELS: &[&str] = &["gas", "propane", "electric", "oil", "battery", "hardwired", "manual"];
const MANUAL_KINDS: &[&str] = &["manual-search", "product-page", "support-page", "manual-pdf", "parts-page"];
const PRIORITIES: &[&str] = &["life_safety", "property_loss", "efficiency", "cosmetic"];
const SCHEDULE_KINDS: &[&str] = &["fixed", "nth_weekday", "months_of_year", "floating", "seasonal", "usage"];
const SEASONS: &[&str] = &["spring", "summer", "autumn", "fall", "winter", "before_first_frost", "after_last_frost"];
const TRACKING_PARAMS: &[&str] = &["utm_", "gclid", "fbclid", "msclkid", "mc_cid", "mc_eid", "_ga", "srsltid"];

fn read<T: serde::de::DeserializeOwned>(path: &Path, rep: &mut Report) -> Option<T> {
    let text = match fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) => {
            rep.err(path, format!("cannot read: {e}"));
            return None;
        }
    };
    match toml::from_str(&text) {
        Ok(v) => Some(v),
        Err(e) => {
            rep.err(path, format!("not valid for the format: {}", e.to_string().trim()));
            None
        }
    }
}

fn toml_files(dir: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = fs::read_dir(dir)
        .map(|rd| rd.filter_map(|e| e.ok().map(|e| e.path())).collect())
        .unwrap_or_default();
    v.retain(|p| p.is_file());
    v.sort();
    v
}

fn stem(p: &Path) -> String {
    p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()
}

pub fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id.starts_with(|c: char| c.is_ascii_lowercase() || c.is_ascii_digit())
        && !id.ends_with('-')
        && !id.contains("--")
        && id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// "N unit" with unit one of day(s), week(s), month(s), year(s). Returns days.
pub fn interval_days(s: &str) -> Option<u32> {
    let mut it = s.split_whitespace();
    let n: u32 = it.next()?.parse().ok()?;
    let unit = it.next()?;
    if it.next().is_some() || n == 0 {
        return None;
    }
    let per = match unit {
        "day" | "days" => 1,
        "week" | "weeks" => 7,
        "month" | "months" => 30,
        "year" | "years" => 365,
        _ => return None,
    };
    let singular = n == 1;
    if singular != !unit.ends_with('s') {
        return None;
    }
    Some(n * per)
}

/// Normalise a model number or pattern: uppercase, drop spaces, hyphens, slashes and dots.
pub fn normalise_model(s: &str) -> String {
    s.chars()
        .filter(|c| !matches!(c, ' ' | '-' | '/' | '.' | '_'))
        .flat_map(|c| c.to_uppercase())
        .collect()
}

/// Check a pattern's syntax. Returns an error message if it is not usable.
pub fn pattern_problem(p: &str) -> Option<String> {
    let n = normalise_model(p);
    if n.is_empty() {
        return Some("is empty".into());
    }
    if let Some(c) = n.chars().find(|c| !(c.is_ascii_alphanumeric() || matches!(c, '#' | '@' | '?' | '*' | '+' | '(' | ')' | ','))) {
        return Some(format!("contains '{c}' (allowed: letters, digits, # @ ? *)"));
    }
    if let Some(c) = n.chars().find(|c| matches!(c, '+' | '(' | ')' | ',')) {
        return Some(format!("contains '{c}'; write one pattern per alternative"));
    }
    let lead = n.chars().take_while(|c| c.is_ascii_alphanumeric()).count();
    if lead < 2 {
        return Some("must start with at least two literal letters or digits".into());
    }
    None
}

/// Whole-string match of a normalised model number against a normalised pattern.
pub fn pattern_matches(pattern: &str, model: &str) -> bool {
    fn go(p: &[char], m: &[char]) -> bool {
        match p.first() {
            None => m.is_empty(),
            Some('*') => (0..=m.len()).any(|i| m[..i].iter().all(|c| c.is_ascii_alphanumeric()) && go(&p[1..], &m[i..])),
            Some(&pc) => match m.first() {
                None => false,
                Some(&mc) => {
                    let ok = match pc {
                        '#' => mc.is_ascii_digit(),
                        '@' => mc.is_ascii_alphabetic(),
                        '?' => mc.is_ascii_alphanumeric(),
                        _ => pc == mc,
                    };
                    ok && go(&p[1..], &m[1..])
                }
            },
        }
    }
    let p: Vec<char> = normalise_model(pattern).chars().collect();
    let m: Vec<char> = normalise_model(model).chars().collect();
    go(&p, &m)
}

/// Whether some model number could match both patterns (both normalised internally).
pub fn patterns_intersect(a: &str, b: &str) -> bool {
    fn class(c: char) -> u8 {
        // bit 1 = digit, bit 2 = letter
        match c {
            '#' => 1,
            '@' => 2,
            '?' | '*' => 3,
            c if c.is_ascii_digit() => 1,
            _ => 2,
        }
    }
    fn one(x: char, y: char) -> bool {
        let lit = |c: char| !matches!(c, '#' | '@' | '?');
        match (lit(x), lit(y)) {
            (true, true) => x == y,
            (true, false) => class(x) & class(y) != 0,
            (false, true) => class(x) & class(y) != 0,
            (false, false) => class(x) & class(y) != 0,
        }
    }
    let a: Vec<char> = normalise_model(a).chars().collect();
    let b: Vec<char> = normalise_model(b).chars().collect();
    let mut memo = std::collections::HashMap::new();
    fn go(a: &[char], b: &[char], i: usize, j: usize, m: &mut std::collections::HashMap<(usize, usize), bool>) -> bool {
        if let Some(&r) = m.get(&(i, j)) {
            return r;
        }
        let r = match (a.get(i), b.get(j)) {
            (None, None) => true,
            (Some('*'), _) if go(a, b, i + 1, j, m) => true,
            (_, Some('*')) if go(a, b, i, j + 1, m) => true,
            (Some('*'), Some(&y)) if y != '*' => go(a, b, i, j + 1, m),
            (Some(&x), Some('*')) if x != '*' => go(a, b, i + 1, j, m),
            (Some('*'), Some('*')) => go(a, b, i + 1, j + 1, m),
            (Some(&x), Some(&y)) => one(x, y) && go(a, b, i + 1, j + 1, m),
            _ => false,
        };
        m.insert((i, j), r);
        r
    }
    go(&a, &b, 0, 0, &mut memo)
}

pub fn host_allowed(host: &str, domains: &[String]) -> bool {
    let host = host.trim_start_matches("www.").to_ascii_lowercase();
    domains.iter().any(|d| {
        let d = d.trim_start_matches("www.").to_ascii_lowercase();
        host == d || host.ends_with(&format!(".{d}"))
    })
}

/// Parse and police a URL. `domains` = None means any host is allowed.
fn check_url(rep: &mut Report, file: &Path, what: &str, raw: &str, domains: Option<&[String]>) {
    let u = match url::Url::parse(raw) {
        Ok(u) => u,
        Err(e) => {
            rep.err(file, format!("{what} '{raw}' is not a valid URL ({e})"));
            return;
        }
    };
    if u.scheme() != "https" {
        rep.err(file, format!("{what} '{raw}' must use https://"));
    }
    if raw.chars().any(char::is_whitespace) {
        rep.err(file, format!("{what} '{raw}' contains spaces"));
    }
    if u.username() != "" || u.password().is_some() {
        rep.err(file, format!("{what} '{raw}' contains credentials"));
    }
    for (k, _) in u.query_pairs() {
        let k = k.to_ascii_lowercase();
        if TRACKING_PARAMS.iter().any(|t| k.starts_with(t)) {
            rep.err(file, format!("{what} '{raw}' has a tracking parameter '{k}'; remove it"));
        }
    }
    let Some(host) = u.host_str() else {
        rep.err(file, format!("{what} '{raw}' has no host"));
        return;
    };
    if let Some(d) = domains {
        if !host_allowed(host, d) {
            rep.err(file, format!("{what} '{raw}' is on '{host}', which is not one of this brand's domains or a shared domain ({})", d.join(", ")));
        }
    }
}

fn check_text(rep: &mut Report, file: &Path, what: &str, s: &str, max: usize) {
    if s.trim().is_empty() {
        rep.err(file, format!("{what} is empty"));
    }
    if s.contains('\n') {
        rep.err(file, format!("{what} must be one line"));
    }
    if s.chars().count() > max {
        rep.err(file, format!("{what} is longer than {max} characters"));
    }
    let lower = s.to_ascii_lowercase();
    if lower.contains("http://") || lower.contains("https://") || lower.contains("www.") {
        rep.err(file, format!("{what} contains a URL; put URLs in url/source fields"));
    }
    if s.contains('"') || s.contains('\u{201c}') || s.contains('\u{201d}') {
        rep.warn(file, format!("{what} contains quotation marks; facts must be in our own words, not quoted"));
    }
}

fn check_schedule(rep: &mut Report, file: &Path, what: &str, s: &toml::Table) {
    let kind = s.get("kind").and_then(|v| v.as_str()).unwrap_or("");
    if !SCHEDULE_KINDS.contains(&kind) {
        rep.err(file, format!("{what}: schedule kind '{kind}' is not one of {}", SCHEDULE_KINDS.join(", ")));
        return;
    }
    let interval = |key: &str, rep: &mut Report| match s.get(key).and_then(|v| v.as_str()) {
        Some(e) => match interval_days(e) {
            Some(d) if (7..=3650).contains(&d) => {}
            Some(_) => rep.err(file, format!("{what}: {key} '{e}' must be between a week and ten years")),
            None => rep.err(file, format!("{what}: {key} '{e}' must look like '3 months'")),
        },
        None => rep.err(file, format!("{what}: schedule needs '{key}'")),
    };
    match kind {
        "fixed" | "floating" => interval("every", rep),
        "seasonal" => {
            let season = s.get("season").and_then(|v| v.as_str()).unwrap_or("");
            if !SEASONS.contains(&season) {
                rep.err(file, format!("{what}: season '{season}' is not one of {}", SEASONS.join(", ")));
            }
        }
        "usage" => {
            if s.get("meter").and_then(|v| v.as_str()).is_none() {
                rep.err(file, format!("{what}: usage schedule needs 'meter'"));
            }
            if s.contains_key("or_every") {
                interval("or_every", rep);
            }
        }
        "months_of_year" => {
            if s.get("months").and_then(|v| v.as_array()).map_or(true, |a| a.is_empty()) {
                rep.err(file, format!("{what}: months_of_year needs 'months'"));
            }
        }
        _ => {}
    }
}

pub fn load(root: &Path) -> (Option<Library>, Report) {
    let mut rep = Report::default();
    let tpath = root.join("reference/templates.toml");
    let dpath = root.join("reference/domains.toml");
    let tl: Option<TemplateList> = read(&tpath, &mut rep);
    let dl: Option<Domains> = read(&dpath, &mut rep);
    let (Some(tl), Some(dl)) = (tl, dl) else {
        return (None, rep);
    };
    if tl.format != 1 {
        rep.err(&tpath, "format must be 1");
    }
    if dl.format != 1 {
        rep.err(&dpath, "format must be 1");
    }
    let templates: BTreeMap<String, TemplateRef> = tl.template.into_iter().map(|t| (t.id.clone(), t)).collect();

    let mut categories = BTreeMap::new();
    for p in toml_files(&root.join("categories")) {
        if p.extension().map_or(true, |e| e != "toml") {
            rep.err(&p, "only .toml files belong in categories/");
            continue;
        }
        if let Some(c) = read::<Category>(&p, &mut rep) {
            categories.insert(stem(&p), c);
        }
    }
    let mut brands = BTreeMap::new();
    for p in toml_files(&root.join("brands")) {
        if p.extension().map_or(true, |e| e != "toml") {
            rep.err(&p, "only .toml files belong in brands/");
            continue;
        }
        if let Some(b) = read::<Brand>(&p, &mut rep) {
            brands.insert(stem(&p), b);
        }
    }
    let mut families = BTreeMap::new();
    let fam_root = root.join("families");
    let mut dirs: Vec<PathBuf> = fs::read_dir(&fam_root)
        .map(|rd| rd.filter_map(|e| e.ok().map(|e| e.path())).collect())
        .unwrap_or_default();
    dirs.sort();
    for d in dirs {
        if !d.is_dir() {
            rep.err(&d, "families/ must contain only brand folders");
            continue;
        }
        for p in toml_files(&d) {
            if p.extension().map_or(true, |e| e != "toml") {
                rep.err(&p, "only .toml files belong in a family folder (no PDFs, images or notes)");
                continue;
            }
            if let Some(f) = read::<Family>(&p, &mut rep) {
                families.insert((stem(&d), stem(&p)), f);
            }
        }
    }
    let lib = Library { templates, shared_domains: dl.shared, categories, brands, families };
    validate(root, &lib, &mut rep);
    (Some(lib), rep)
}

fn validate(root: &Path, lib: &Library, rep: &mut Report) {
    let shared = &lib.shared_domains;

    // Categories.
    for (stem, c) in &lib.categories {
        let p = root.join(format!("categories/{stem}.toml"));
        if c.format != 1 {
            rep.err(&p, "format must be 1");
        }
        if !valid_id(&c.id) || &c.id != stem {
            rep.err(&p, format!("id '{}' must be a valid id equal to the file name", c.id));
        }
        check_text(rep, &p, "name", &c.name, 80);
        check_text(rep, &p, "why_brands", &c.why_brands, 400);
        if c.why_brands.trim() == "TODO" {
            rep.err(&p, "why_brands is still TODO");
        }
        if let Some(t) = &c.template {
            if !lib.templates.contains_key(t) {
                rep.err(&p, format!("template '{t}' is not in reference/templates.toml"));
            }
        }
        if let Some(s) = &c.why_brands_source {
            check_url(rep, &p, "why_brands_source", s, None);
        }
        let mut seen = BTreeSet::new();
        for b in &c.brands {
            if !seen.insert(b) {
                rep.err(&p, format!("brand '{b}' listed twice"));
            }
            if !lib.brands.contains_key(b) {
                rep.err(&p, format!("brand '{b}' has no brands/{b}.toml"));
            }
        }
        if c.brands.is_empty() {
            rep.warn(&p, "no brands listed yet");
        }
    }

    // Brands.
    let mut alias_owner: HashMap<String, Vec<(String, String)>> = HashMap::new();
    for (stem, b) in &lib.brands {
        let p = root.join(format!("brands/{stem}.toml"));
        if b.format != 1 {
            rep.err(&p, "format must be 1");
        }
        if !valid_id(&b.id) || &b.id != stem {
            rep.err(&p, format!("id '{}' must be a valid id equal to the file name", b.id));
        }
        check_text(rep, &p, "name", &b.name, 80);
        if b.domains.is_empty() {
            rep.err(&p, "domains must list at least one official domain");
        }
        for d in &b.domains {
            if d.contains('/') || d.contains(':') || !d.contains('.') || d.chars().any(|c| c.is_whitespace() || c.is_ascii_uppercase()) {
                rep.err(&p, format!("domain '{d}' must be a bare lowercase host name like 'example.com'"));
            }
        }
        let allowed: Vec<String> = b.domains.iter().chain(shared.iter()).cloned().collect();
        check_url(rep, &p, "website", &b.website, Some(&allowed));
        check_url(rep, &p, "support_url", &b.support_url, Some(&allowed));
        if let Some(u) = &b.manual_search_url {
            check_url(rep, &p, "manual_search_url", u, Some(&allowed));
        }
        if let Some(ph) = &b.phone {
            let digits = ph.chars().filter(char::is_ascii_digit).count();
            if !(10..=15).contains(&digits) || ph.chars().any(|c| !(c.is_ascii_digit() || " +-().".contains(c))) {
                rep.err(&p, format!("phone '{ph}' should be digits with + - ( ) and spaces only"));
            }
        }
        for s in &b.sources {
            check_url(rep, &p, "source", &s.url, Some(&allowed));
        }
        for a in std::iter::once(&b.name).chain(b.aliases.iter()) {
            let n = normalise_model(a).chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>();
            if n.len() < 2 {
                rep.err(&p, format!("alias '{a}' is too short to match on a label"));
                continue;
            }
            alias_owner.entry(n).or_default().push((stem.clone(), a.clone()));
        }
    }

    for owners in alias_owner.values() {
        for (i, (b1, a1)) in owners.iter().enumerate() {
            for (b2, _) in owners.iter().skip(i + 1) {
                if b1 == b2 {
                    continue;
                }
                let declared = |x: &String, y: &String| lib.brands.get(x).map_or(false, |b| b.same_label_as.contains(y));
                let p = root.join(format!("brands/{b1}.toml"));
                if declared(b1, b2) || declared(b2, b1) {
                    rep.warn(&p, format!("'{a1}' is also how brand '{b2}' is labelled (declared in same_label_as); the app must use the category to tell them apart"));
                } else {
                    rep.err(&p, format!("name or alias '{a1}' also matches brand '{b2}'; remove the duplicate, or if two companies really print the same name, list each other in same_label_as"));
                }
            }
        }
    }
    for (stem, b) in &lib.brands {
        for o in &b.same_label_as {
            if !lib.brands.contains_key(o) || o == stem {
                rep.err(&root.join(format!("brands/{stem}.toml")), format!("same_label_as '{o}' is not another brand id"));
            }
        }
    }

    // Families.
    let mut pairs_with_families: BTreeSet<(String, String)> = BTreeSet::new();
    for ((bdir, fstem), f) in &lib.families {
        let p = root.join(format!("families/{bdir}/{fstem}.toml"));
        pairs_with_families.insert((f.category.clone(), f.brand.clone()));
        if f.format != 1 {
            rep.err(&p, "format must be 1");
        }
        if !valid_id(&f.id) || &f.id != fstem {
            rep.err(&p, format!("id '{}' must be a valid id equal to the file name", f.id));
        }
        if &f.brand != bdir {
            rep.err(&p, format!("brand '{}' must equal the folder name '{bdir}'", f.brand));
        }
        let Some(brand) = lib.brands.get(&f.brand) else {
            rep.err(&p, format!("brand '{}' has no brands/{}.toml", f.brand, f.brand));
            continue;
        };
        check_text(rep, &p, "name", &f.name, 120);
        if let Some(d) = &f.description {
            check_text(rep, &p, "description", d, 300);
        }
        if let Some(n) = &f.note {
            check_text(rep, &p, "note", n, 400);
        }
        if !STATUSES.contains(&f.status.as_str()) {
            rep.err(&p, format!("status '{}' must be one of {}", f.status, STATUSES.join(", ")));
        }
        for fu in &f.fuel {
            if !FUELS.contains(&fu.as_str()) {
                rep.err(&p, format!("fuel '{fu}' must be one of {}", FUELS.join(", ")));
            }
        }
        let cat = lib.categories.get(&f.category);
        match cat {
            None => rep.err(&p, format!("category '{}' does not exist in categories/", f.category)),
            Some(c) if !c.brands.contains(&f.brand) => {
                rep.err(&p, format!("brand '{}' is not in categories/{}.toml brands list", f.brand, f.category))
            }
            _ => {}
        }
        let extends = f.extends.clone().or_else(|| cat.and_then(|c| c.template.clone()));
        let parent = match &extends {
            Some(t) => match lib.templates.get(t) {
                Some(tr) => Some(tr),
                None => {
                    rep.err(&p, format!("extends '{t}' is not a generic template id in reference/templates.toml"));
                    None
                }
            },
            None => None,
        };
        if let (Some(e), Some(c)) = (&f.extends, cat) {
            if c.template.as_deref() != Some(e.as_str()) {
                rep.warn(&p, format!("extends '{e}' differs from the category's template {:?}", c.template));
            }
        }

        // Model patterns.
        for pat in f.model_patterns.iter().chain(f.unconfirmed_patterns.iter()) {
            if let Some(why) = pattern_problem(pat) {
                rep.err(&p, format!("model pattern '{pat}' {why}"));
            } else {
                let n = normalise_model(pat);
                let lead = n.chars().take_while(|c| *c != '*').count();
                if lead < 4 && n.contains('*') {
                    rep.warn(&p, format!("model pattern '{pat}' is very broad (fewer than four characters before '*')"));
                }
            }
        }
        for pat in &f.model_patterns {
            if f.unconfirmed_patterns.contains(pat) {
                rep.err(&p, format!("pattern '{pat}' is listed as both confirmed and unconfirmed"));
            }
        }
        if (!f.model_patterns.is_empty() || !f.unconfirmed_patterns.is_empty()) && f.pattern_sources.is_empty() {
            rep.warn(&p, "model patterns without pattern_sources: list the official pages that show these model numbers");
        }
        if !f.model_patterns.is_empty() && f.model_examples.is_empty() {
            rep.warn(&p, "model_patterns without model_examples: add real model numbers from the cited pages");
        }
        for ex in &f.model_examples {
            if normalise_model(ex).chars().any(|c| !c.is_ascii_alphanumeric()) {
                rep.err(&p, format!("model example '{ex}' must be letters and digits (spaces, - / . allowed)"));
            }
            if normalise_model(ex).len() < 4 {
                rep.warn(&p, format!("model example '{ex}' is very short; make sure it is a full model number, not a series name"));
            }
            let pats: Vec<&String> = f.model_patterns.iter().chain(f.unconfirmed_patterns.iter()).collect();
            if !pats.is_empty() && !pats.iter().any(|pat| pattern_matches(pat, ex)) {
                rep.err(&p, format!("model example '{ex}' matches none of the model patterns"));
            }
            for ((ob, of), other) in &lib.families {
                if ob == bdir && of != fstem && other.model_patterns.iter().any(|pat| pattern_matches(pat, ex)) {
                    rep.warn(&p, format!("model example '{ex}' also matches a pattern of {ob}/{of}; make the patterns more specific"));
                }
            }
        }

        // URLs: on the brand's domains, and each one listed in [[sources]].
        let allowed: Vec<String> = brand.domains.iter().chain(shared.iter()).cloned().collect();
        let source_urls: BTreeSet<&str> = f.sources.iter().map(|s| s.url.as_str()).collect();
        let mut used: BTreeSet<&str> = BTreeSet::new();
        for (what, u) in f.urls() {
            check_url(rep, &p, what, u, Some(&allowed));
            used.insert(u);
            if what != "manual" && what != "recall" && !source_urls.contains(u) {
                rep.err(&p, format!("{what} '{u}' is not listed in [[sources]]"));
            }
        }
        for m in &f.manuals {
            if m.source.is_none() && !source_urls.contains(m.url.as_str()) {
                rep.err(&p, format!("manual '{}' needs a source, or its url listed in [[sources]]", m.url));
            }
        }
        let mut seen_src = BTreeSet::new();
        for s in &f.sources {
            check_url(rep, &p, "source", &s.url, Some(&allowed));
            let said = format!("{} {}", s.title.as_deref().unwrap_or(""), s.note.as_deref().unwrap_or("")).to_ascii_lowercase();
            if !s.unverified && !s.url.to_ascii_lowercase().contains(".pdf") && ["not opened", "not fetched", "not checked", "not read", "search result"].iter().any(|k| said.contains(k)) {
                rep.warn(&p, format!("source '{}' says it was not opened; open it, or set unverified = true", s.url));
            }
            if !seen_src.insert(s.url.as_str()) {
                rep.err(&p, format!("source '{}' listed twice", s.url));
            }
            if !used.contains(s.url.as_str()) {
                rep.warn(&p, format!("source '{}' is not used by any entry", s.url));
            }
        }
        if f.manuals.is_empty() {
            rep.warn(&p, "no [[manuals]] links: the app has nothing to fetch");
        }

        // Entries.
        for m in &f.manuals {
            if !MANUAL_KINDS.contains(&m.kind.as_str()) {
                rep.err(&p, format!("manual kind '{}' must be one of {}", m.kind, MANUAL_KINDS.join(", ")));
            }
            check_text(rep, &p, "manual title", &m.title, 120);
        }
        for fa in &f.facts {
            if fa.topic.is_empty() || fa.topic.len() > 32 || fa.topic.chars().any(|c| !(c.is_ascii_lowercase() || c == ' ' || c == '-' || c == '_')) {
                rep.err(&p, format!("fact topic '{}' must be a short lowercase word or two", fa.topic));
            }
            check_text(rep, &p, &format!("fact '{}'", fa.topic), &fa.text, 300);
        }
        let parent_tasks: BTreeSet<&str> = parent.map(|t| t.tasks.iter().map(String::as_str).collect()).unwrap_or_default();
        let own_tasks: BTreeSet<&str> = f.tasks.iter().map(|t| t.key.as_str()).collect();
        for c in &f.consumables {
            check_text(rep, &p, "consumable name", &c.name, 80);
            if c.part.is_none() && c.size.is_none() && c.replace_every.is_none() {
                rep.err(&p, format!("consumable '{}' needs a part, size or replace_every", c.name));
            }
            if let Some(r) = &c.replace_every {
                if interval_days(r).is_none() {
                    rep.err(&p, format!("consumable '{}': replace_every '{r}' must look like '6 months'", c.name));
                }
            }
            if let Some(t) = &c.for_task {
                if !parent_tasks.contains(t.as_str()) && !own_tasks.contains(t.as_str()) {
                    rep.err(&p, format!("consumable '{}': for_task '{t}' is not a task of '{}' or of this family", c.name, extends.as_deref().unwrap_or("(none)")));
                }
            }
        }
        let mut seen_keys = BTreeSet::new();
        for t in &f.tasks {
            let what = format!("task '{}'", t.key);
            if !seen_keys.insert(t.key.as_str()) {
                rep.err(&p, format!("{what} appears twice"));
            }
            if t.key.is_empty() || t.key.chars().any(|c| !(c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')) {
                rep.err(&p, format!("{what}: key must be lowercase letters, digits and underscores"));
            }
            let is_override = parent_tasks.contains(t.key.as_str());
            if !is_override {
                for (field, present) in [
                    ("title", t.title.is_some()),
                    ("priority", t.priority.is_some()),
                    ("schedule", t.schedule.is_some()),
                    ("minutes", t.minutes.is_some()),
                    ("steps", t.steps.is_some()),
                    ("why", t.why.is_some()),
                ] {
                    if !present {
                        rep.err(&p, format!("{what} is a new task (not a key of '{}'), so it needs '{field}'", extends.as_deref().unwrap_or("no template")));
                    }
                }
            } else if t.title.is_none() && t.priority.is_none() && t.schedule.is_none() && t.minutes.is_none() && t.steps.is_none() && t.why.is_none() && t.window.is_none() && t.when.is_none() {
                rep.err(&p, format!("{what} overrides nothing; remove it or say what differs"));
            }
            if let Some(pr) = &t.priority {
                if !PRIORITIES.contains(&pr.as_str()) {
                    rep.err(&p, format!("{what}: priority '{pr}' must be one of {}", PRIORITIES.join(", ")));
                }
            }
            if let Some(s) = &t.schedule {
                check_schedule(rep, &p, &what, s);
                if is_override {
                    let kind = s.get("kind").and_then(|v| v.as_str()).unwrap_or("");
                    let val = s.get("every").or_else(|| s.get("season")).or_else(|| s.get("or_every")).and_then(|v| v.as_str()).unwrap_or("");
                    let summary = format!("{kind} {val}");
                    if kind == "usage" {
                        let meter = s.get("meter").and_then(|v| v.as_str()).unwrap_or("");
                        if !parent.map_or(false, |tr| tr.meters.iter().any(|m| m == meter)) {
                            rep.err(&p, format!("{what}: usage meter '{meter}' is not a meter of the parent template"));
                        }
                        if s.get("threshold").and_then(|v| v.as_float().or(v.as_integer().map(|i| i as f64))).map_or(true, |x| x <= 0.0) {
                            rep.err(&p, format!("{what}: usage schedule needs a positive threshold"));
                        }
                    }
                    if parent.and_then(|tr| tr.schedules.get(&t.key)) == Some(&summary) {
                        rep.warn(&p, format!("{what}: schedule repeats the generic template ({summary}); drop it or put the guidance in a fact"));
                    }
                }
            }
            if let Some(m) = t.minutes {
                if !(1..=600).contains(&m) {
                    rep.err(&p, format!("{what}: minutes must be 1 to 600"));
                }
            }
            if let Some(st) = &t.steps {
                if !(3..=7).contains(&st.len()) {
                    rep.err(&p, format!("{what}: needs 3 to 7 steps"));
                }
                for s in st {
                    check_text(rep, &p, &format!("{what} step"), s, 200);
                }
            }
            if let Some(w) = &t.why {
                check_text(rep, &p, &format!("{what} why"), w, 200);
            }
            if let Some(ti) = &t.title {
                check_text(rep, &p, &format!("{what} title"), ti, 100);
            }
        }
        if let Some(w) = &f.warranty {
            check_text(rep, &p, "warranty summary", &w.summary, 300);
        }
        for r in &f.recalls {
            check_text(rep, &p, "recall title", &r.title, 200);
        }
        if f.facts.is_empty() && f.consumables.is_empty() && f.tasks.is_empty() && f.warranty.is_none() {
            rep.warn(&p, "no facts, consumables, tasks or warranty yet");
        }
    }

    // Confirmed patterns of two families of the same brand must not overlap.
    let fams: Vec<_> = lib.families.iter().collect();
    for (i, ((b1, f1), x)) in fams.iter().enumerate() {
        for ((b2, f2), y) in fams.iter().skip(i + 1) {
            if b1 != b2 {
                continue;
            }
            let pairs = x.model_patterns.iter().flat_map(|p| y.model_patterns.iter().chain(y.unconfirmed_patterns.iter()).map(move |q| (p, q))).chain(x.unconfirmed_patterns.iter().flat_map(|p| y.model_patterns.iter().map(move |q| (p, q))));
            for (p, q) in pairs {
                {
                    if patterns_intersect(p, q) {
                        rep.warn(&root.join(format!("families/{b1}/{f1}.toml")), format!("model pattern '{p}' overlaps '{q}' of {b2}/{f2}: one model number could match both families"));
                    }
                }
            }
        }
    }

    for (cid, c) in &lib.categories {
        for b in &c.brands {
            if !pairs_with_families.contains(&(cid.clone(), b.clone())) {
                rep.warn(&root.join(format!("categories/{cid}.toml")), format!("brand '{b}' has no families in this category yet"));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids() {
        assert!(valid_id("ao-smith"));
        assert!(valid_id("3m"));
        assert!(!valid_id("Ao"));
        assert!(!valid_id("a--b"));
    }

    #[test]
    fn intervals() {
        assert_eq!(interval_days("1 year"), Some(365));
        assert_eq!(interval_days("6 months"), Some(180));
        assert_eq!(interval_days("1 months"), None);
        assert_eq!(interval_days("2 week"), None);
        assert_eq!(interval_days("monthly"), None);
    }

    #[test]
    fn patterns() {
        assert!(pattern_problem("WRF5##*").is_none());
        assert!(pattern_problem("#*").is_some());
        assert!(pattern_problem("W*").is_some());
        assert!(pattern_matches("WRF5##*", "wrf555sdfz"));
        assert!(pattern_matches("XG##T##HE##U#", "XG50T12HE40U0"));
        assert!(pattern_matches("PROG##-##N RH67", "PROG50-38N RH67"));
        assert!(!pattern_matches("WRF5##", "WRF555SDFZ"));
        assert!(!pattern_matches("XG@#", "XG55"));
    }

    #[test]
    fn intersections() {
        assert!(patterns_intersect("EL##K*", "EL16KC1"));
        assert!(patterns_intersect("WRF5##*", "WRF*"));
        assert!(!patterns_intersect("WFW####@*", "WTW####@*"));
        assert!(!patterns_intersect("RG1*", "RG2*"));
        assert!(patterns_intersect("GD9*", "G@9S*"));
        assert!(!patterns_intersect("AB#", "AB@"));
        assert!(patterns_intersect("AB?", "AB@"));
    }

    #[test]
    fn hosts() {
        let d = vec!["rheem.com".to_string()];
        assert!(host_allowed("www.rheem.com", &d));
        assert!(host_allowed("docs.rheem.com", &d));
        assert!(!host_allowed("notrheem.com", &d));
        assert!(!host_allowed("rheem.com.evil.net", &d));
    }
}
