//! Model identification and tier resolution.

use crate::config::Config;
use glob::Pattern;
use std::cmp::Ordering;

pub const DEFAULT_MODEL_ID: &str = "claude-sonnet-4-6";

/// Resolves model IDs to capability tiers.
pub struct ModelResolver {
    /// Compiled patterns: (pattern, tier_name)
    patterns: Vec<PatternEntry>,
    default_tier: String,
}

struct PatternEntry {
    pattern: Pattern,
    tier: String,
    prefix_len: usize,
    contains: Option<std::ops::Range<usize>>,
}

impl ModelResolver {
    /// Create a new resolver from config.
    pub fn new(config: &Config) -> Self {
        let mut patterns: Vec<PatternEntry> = config
            .models
            .iter()
            .filter_map(|(pattern, tier)| {
                let prefix_len = pattern.find(['*', '?', '[']).unwrap_or(pattern.len());
                let contains = pattern[prefix_len..]
                    .strip_prefix('*')
                    .and_then(|tail| tail.strip_suffix('*'))
                    .filter(|text| !text.is_empty() && !text.contains(['*', '?', '[']))
                    .map(|_| prefix_len + 1..pattern.len() - 1);
                Pattern::new(pattern).ok().map(|p| PatternEntry {
                    pattern: p,
                    tier: tier.clone(),
                    prefix_len,
                    contains,
                })
            })
            .collect();

        // Ensure deterministic precedence: more specific patterns match first.
        patterns.sort_by(|a, b| pattern_precedence(a.pattern.as_str(), b.pattern.as_str()));

        Self {
            patterns,
            default_tier: config.defaults.tier.clone(),
        }
    }

    /// Resolve a model ID to its tier name.
    ///
    /// Supports canonical tier names plus neutral aliases:
    /// - AGI: `a`, `agi`, `architect`
    /// - Engineer: `e`, `eng`, `engineer`, `standard`
    /// - Monkey: `m`, `monkey`, `basic`, `simple`
    ///
    /// Aliases are hardcoded for ecosystem consistency - shared skills
    /// always use canonical names (agi/engineer/monkey).
    pub fn resolve(&self, model_id: &str) -> &str {
        // Built-in tier aliases for quick access
        // Canonical names + neutral aliases (hardcoded for skill portability)
        match model_id {
            "a" | "agi" | "architect" => return "agi",
            "e" | "eng" | "engineer" | "standard" => return "engineer",
            "m" | "monkey" | "basic" | "simple" => return "monkey",
            _ => {}
        }

        // Prefer explicit provider rules before retrying the bare model ID.
        self.lookup(model_id)
            .or_else(|| {
                model_id
                    .rsplit_once('/')
                    .and_then(|(_, id)| self.lookup(id))
            })
            .unwrap_or(&self.default_tier)
    }

    fn lookup(&self, id: &str) -> Option<&str> {
        self.patterns.iter().find_map(|entry| {
            let raw = entry.pattern.as_str();
            if !id.starts_with(&raw[..entry.prefix_len]) {
                return None;
            }
            let matches = match &raw[entry.prefix_len..] {
                "" => id.len() == raw.len(),
                "*" => true,
                _ if let Some(range) = &entry.contains => {
                    id[entry.prefix_len..].contains(&raw[range.clone()])
                }
                _ => entry.pattern.matches(id),
            };
            matches.then_some(entry.tier.as_str())
        })
    }
}

fn pattern_precedence(a: &str, b: &str) -> Ordering {
    let a_wc = wildcard_count(a);
    let b_wc = wildcard_count(b);

    a_wc.cmp(&b_wc) // fewer wildcards first
        .then_with(|| b.len().cmp(&a.len())) // longer patterns first
        .then_with(|| a.cmp(b)) // stable tie-breaker
}

fn wildcard_count(pattern: &str) -> usize {
    pattern.chars().filter(|ch| matches!(ch, '*' | '?')).count()
}

/// Model context passed to templates.
#[derive(Debug, Clone, serde::Serialize)]
pub struct ModelContext {
    pub id: String,
    pub tier: String,
}

impl ModelContext {
    /// Create model context from ID and tier name.
    pub fn new(model_id: &str, tier_name: &str) -> Self {
        Self {
            id: model_id.to_string(),
            tier: tier_name.to_string(),
        }
    }
}

#[cfg(test)]
mod tests;
