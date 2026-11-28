//! `--links`: re-check every URL in the library, politely.
//!
//! - Identifies as a generic client with the repository URL, nothing personal.
//! - Sends one request at a time, waits between requests, and waits longer
//!   between requests to the same host.
//! - Tries HEAD first and falls back to GET (without reading the body) when a
//!   server does not answer HEAD properly. Bodies are never downloaded.

use crate::check::Library;
use std::collections::{BTreeMap, HashMap};
use std::thread::sleep;
use std::time::{Duration, Instant};

const USER_AGENT: &str = "housewright-library-linkcheck/0.1 (+https://github.com/holdTheDoorHoid/housewright-library)";
const GAP_ANY: Duration = Duration::from_millis(500);
const GAP_SAME_HOST: Duration = Duration::from_secs(3);

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Outcome {
    /// 2xx, or a redirect that ends in 2xx.
    Ok,
    /// 404 / 410 / host not found: the link is gone.
    Dead,
    /// 401 / 403 / 429 / 503 and similar: the site refused an automated client.
    /// Not proof the page is gone; check by hand.
    Blocked,
    /// Anything else: timeouts, 5xx, TLS failures.
    Error,
}

/// Every distinct URL with the files that use it.
pub fn collect(lib: &Library) -> BTreeMap<String, Vec<String>> {
    let mut m: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut add = |u: &str, file: String| m.entry(u.to_string()).or_default().push(file);
    for (id, c) in &lib.categories {
        if let Some(s) = &c.why_brands_source {
            add(s, format!("categories/{id}.toml"));
        }
    }
    for (id, b) in &lib.brands {
        let f = format!("brands/{id}.toml");
        add(&b.website, f.clone());
        add(&b.support_url, f.clone());
        if let Some(u) = &b.manual_search_url {
            add(u, f.clone());
        }
        for s in &b.sources {
            add(&s.url, f.clone());
        }
    }
    for ((b, id), fam) in &lib.families {
        let f = format!("families/{b}/{id}.toml");
        for (_, u) in fam.urls() {
            add(u, f.clone());
        }
        for s in &fam.sources {
            add(&s.url, f.clone());
        }
    }
    for files in m.values_mut() {
        files.sort();
        files.dedup();
    }
    m
}

fn host_of(u: &str) -> String {
    url::Url::parse(u).ok().and_then(|u| u.host_str().map(str::to_string)).unwrap_or_default()
}

/// Order URLs round-robin across hosts so no host is hit back to back.
fn interleave(urls: Vec<String>) -> Vec<String> {
    let mut by_host: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for u in urls {
        by_host.entry(host_of(&u)).or_default().push(u);
    }
    let mut queues: Vec<std::vec::IntoIter<String>> = by_host.into_values().map(Vec::into_iter).collect();
    let mut out = Vec::new();
    loop {
        let mut any = false;
        for q in queues.iter_mut() {
            if let Some(u) = q.next() {
                out.push(u);
                any = true;
            }
        }
        if !any {
            return out;
        }
    }
}

fn classify(status: u16) -> Outcome {
    match status {
        200..=399 => Outcome::Ok,
        404 | 410 => Outcome::Dead,
        401 | 403 | 406 | 429 | 503 | 999 => Outcome::Blocked,
        _ => Outcome::Error,
    }
}

fn probe(agent: &ureq::Agent, u: &str) -> (Outcome, String) {
    let head = agent.head(u).call();
    let first = match head {
        Ok(r) => r.status().as_u16(),
        Err(e) => return network_error(e),
    };
    if classify(first) == Outcome::Ok {
        return (Outcome::Ok, first.to_string());
    }
    // Many servers mishandle HEAD (405, 404, 403); confirm with a GET whose body we drop.
    match agent.get(u).call() {
        Ok(r) => {
            let s = r.status().as_u16();
            (classify(s), if s == first { s.to_string() } else { format!("HEAD {first}, GET {s}") })
        }
        Err(e) => network_error(e),
    }
}

fn network_error(e: ureq::Error) -> (Outcome, String) {
    let msg = e.to_string();
    let lower = msg.to_ascii_lowercase();
    if lower.contains("dns") || lower.contains("resolve") || lower.contains("host not found") || lower.contains("failed to lookup") {
        (Outcome::Dead, format!("host not found ({msg})"))
    } else {
        (Outcome::Error, msg)
    }
}

pub fn run(lib: &Library, limit: Option<usize>) -> bool {
    let all = collect(lib);
    let mut urls = interleave(all.keys().cloned().collect());
    if let Some(n) = limit {
        urls.truncate(n);
    }
    let config = ureq::Agent::config_builder()
        .user_agent(USER_AGENT)
        .timeout_global(Some(Duration::from_secs(25)))
        .http_status_as_error(false)
        .max_redirects(10)
        .build();
    let agent: ureq::Agent = config.into();

    let mut last_any = Instant::now() - GAP_ANY;
    let mut last_host: HashMap<String, Instant> = HashMap::new();
    let mut results: Vec<(Outcome, String, String)> = Vec::new();
    let total = urls.len();
    for (i, u) in urls.into_iter().enumerate() {
        let host = host_of(&u);
        let mut wait = GAP_ANY.saturating_sub(last_any.elapsed());
        if let Some(t) = last_host.get(&host) {
            wait = wait.max(GAP_SAME_HOST.saturating_sub(t.elapsed()));
        }
        sleep(wait);
        let (outcome, detail) = probe(&agent, &u);
        last_any = Instant::now();
        last_host.insert(host, last_any);
        eprintln!("[{}/{}] {:?} {} {}", i + 1, total, outcome, detail, u);
        results.push((outcome, u, detail));
    }

    let count = |o: Outcome| results.iter().filter(|r| r.0 == o).count();
    let (ok, dead, blocked, err) = (count(Outcome::Ok), count(Outcome::Dead), count(Outcome::Blocked), count(Outcome::Error));
    println!("# Link check\n");
    println!("Checked {total} distinct URLs: {ok} ok, {dead} dead, {blocked} blocked automated checking, {err} other errors.");
    if total > 0 {
        println!("Dead-link rate: {:.1}% (blocked and errors are not counted as dead).", 100.0 * dead as f64 / total as f64);
    }
    results.sort();
    for (o, title) in [(Outcome::Dead, "Dead"), (Outcome::Error, "Errors"), (Outcome::Blocked, "Blocked (check by hand)")] {
        let rows: Vec<_> = results.iter().filter(|r| r.0 == o).collect();
        if rows.is_empty() {
            continue;
        }
        println!("\n## {title}\n");
        for (_, u, d) in rows {
            println!("- {u} ({d}) used in {}", all[u].join(", "));
        }
    }
    dead == 0
}
