#![allow(dead_code)]
//! The library's file types, as described in FORMAT.md.
//!
//! Every struct denies unknown fields so that typos are reported instead of
//! being silently ignored.

use serde::Deserialize;
use toml::value::Datetime;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TemplateList {
    pub format: u32,
    #[allow(dead_code)]
    pub app_commit: Option<String>,
    #[serde(default)]
    pub template: Vec<TemplateRef>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TemplateRef {
    pub id: String,
    #[allow(dead_code)]
    pub category: String,
    #[serde(default)]
    pub tasks: Vec<String>,
    #[serde(default)]
    #[allow(dead_code)]
    pub fields: Vec<String>,
    #[serde(default)]
    pub meters: Vec<String>,
    /// Task key -> "kind every-or-season", e.g. "fixed 1 year".
    #[serde(default)]
    pub schedules: std::collections::BTreeMap<String, String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Domains {
    pub format: u32,
    #[serde(default)]
    pub shared: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Category {
    pub format: u32,
    pub id: String,
    pub name: String,
    pub template: Option<String>,
    #[serde(default)]
    pub life_safety: bool,
    #[serde(default)]
    pub brands: Vec<String>,
    pub why_brands: String,
    pub why_brands_source: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Brand {
    pub format: u32,
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub aliases: Vec<String>,
    pub parent: Option<String>,
    /// Other brands printed with the same name on labels (a different company).
    #[serde(default)]
    pub same_label_as: Vec<String>,
    pub domains: Vec<String>,
    pub website: String,
    pub support_url: String,
    pub manual_search_url: Option<String>,
    pub phone: Option<String>,
    pub note: Option<String>,
    #[serde(default)]
    pub unverified: bool,
    #[serde(default)]
    pub sources: Vec<Source>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub url: String,
    pub title: Option<String>,
    pub checked: Datetime,
    #[serde(default)]
    pub unverified: bool,
    pub note: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Family {
    pub format: u32,
    pub id: String,
    pub brand: String,
    pub name: String,
    pub category: String,
    pub extends: Option<String>,
    #[serde(default)]
    pub fuel: Vec<String>,
    pub status: String,
    pub years: Option<String>,
    #[serde(default)]
    pub model_patterns: Vec<String>,
    #[serde(default)]
    pub unconfirmed_patterns: Vec<String>,
    #[serde(default)]
    pub pattern_sources: Vec<String>,
    #[serde(default)]
    pub model_examples: Vec<String>,
    pub description: Option<String>,
    #[serde(default)]
    pub unverified: bool,
    pub note: Option<String>,
    #[serde(default)]
    pub manuals: Vec<Manual>,
    #[serde(default)]
    pub facts: Vec<Fact>,
    #[serde(default)]
    pub consumables: Vec<Consumable>,
    #[serde(default)]
    pub tasks: Vec<Task>,
    pub warranty: Option<Warranty>,
    #[serde(default)]
    pub recalls: Vec<Recall>,
    #[serde(default)]
    pub sources: Vec<Source>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manual {
    pub kind: String,
    pub title: String,
    pub url: String,
    pub source: Option<String>,
    #[serde(default)]
    pub unverified: bool,
    pub note: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fact {
    pub topic: String,
    pub text: String,
    pub source: String,
    #[serde(default)]
    pub unverified: bool,
    pub note: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Consumable {
    pub name: String,
    pub part: Option<String>,
    #[serde(default)]
    pub alternates: Vec<String>,
    pub size: Option<String>,
    pub replace_every: Option<String>,
    pub for_task: Option<String>,
    pub source: String,
    #[serde(default)]
    pub unverified: bool,
    pub note: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Task {
    pub key: String,
    pub title: Option<String>,
    pub priority: Option<String>,
    pub schedule: Option<toml::Table>,
    pub minutes: Option<i64>,
    pub steps: Option<Vec<String>>,
    pub why: Option<String>,
    pub window: Option<toml::Table>,
    pub when: Option<toml::Table>,
    pub completion_fields: Option<toml::Value>,
    pub source: String,
    #[serde(default)]
    pub unverified: bool,
    pub note: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Warranty {
    pub summary: String,
    pub length: Option<String>,
    pub source: String,
    #[serde(default)]
    pub unverified: bool,
    pub note: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Recall {
    pub title: String,
    pub date: Option<Datetime>,
    pub url: String,
    #[serde(default)]
    pub unverified: bool,
    pub note: Option<String>,
}

impl Family {
    /// Number of entries marked `unverified = true` (the family itself counts as one).
    pub fn unverified_count(&self) -> usize {
        usize::from(self.unverified)
            + self.manuals.iter().filter(|m| m.unverified).count()
            + self.facts.iter().filter(|f| f.unverified).count()
            + self.consumables.iter().filter(|c| c.unverified).count()
            + self.tasks.iter().filter(|t| t.unverified).count()
            + self.warranty.as_ref().map_or(0, |w| usize::from(w.unverified))
            + self.sources.iter().filter(|s| s.unverified).count()
            + self.recalls.iter().filter(|r| r.unverified).count()
    }

    /// Every URL this family points at, with what kind of reference it is.
    pub fn urls(&self) -> Vec<(&'static str, &str)> {
        let mut v = Vec::new();
        for m in &self.manuals {
            v.push(("manual", m.url.as_str()));
            if let Some(s) = &m.source {
                v.push(("manual source", s.as_str()));
            }
        }
        for f in &self.facts {
            v.push(("fact source", f.source.as_str()));
        }
        for s in &self.pattern_sources {
            v.push(("pattern source", s.as_str()));
        }
        for c in &self.consumables {
            v.push(("consumable source", c.source.as_str()));
        }
        for t in &self.tasks {
            v.push(("task source", t.source.as_str()));
        }
        if let Some(w) = &self.warranty {
            v.push(("warranty source", w.source.as_str()));
        }
        for r in &self.recalls {
            v.push(("recall", r.url.as_str()));
        }
        v
    }
}
