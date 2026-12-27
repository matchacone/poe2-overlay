use std::collections::{HashMap, VecDeque};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RateLimitEvent {
    pub bucket: String,
    pub retry_after_ms: u64,
    pub remaining: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RateLimitRule {
    pub max_hits: u32,
    pub period_secs: u64,
    pub penalty_secs: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RateLimitState {
    pub current_hits: u32,
    pub period_secs: u64,
    pub active_penalty_secs: u64,
}

#[derive(Debug, Default)]
struct BucketState {
    rules: Vec<RateLimitRule>,
    timestamps_ms: VecDeque<u64>,
    blocked_until_ms: u64,
    remaining_hint: Option<u32>,
}

/// Parses comma-separated GGG rule triplets like `"2:10:60,5:60:300"`.
pub fn parse_rule_triplets(header: &str) -> Vec<RateLimitRule> {
    header
        .split(',')
        .filter_map(|part| {
            let mut fields = part.trim().split(':');
            let max_hits = fields.next()?.trim().parse::<u32>().ok()?;
            let period_secs = fields.next()?.trim().parse::<u64>().ok()?;
            let penalty_secs = fields.next()?.trim().parse::<u64>().ok()?;
            if max_hits == 0 || period_secs == 0 {
                return None;
            }
            Some(RateLimitRule {
                max_hits,
                period_secs,
                penalty_secs,
            })
        })
        .collect()
}

/// Parses comma-separated GGG state triplets like `"1:10:0,3:60:0"`.
pub fn parse_state_triplets(header: &str) -> Vec<RateLimitState> {
    header
        .split(',')
        .filter_map(|part| {
            let mut fields = part.trim().split(':');
            let current_hits = fields.next()?.trim().parse::<u32>().ok()?;
            let period_secs = fields.next()?.trim().parse::<u64>().ok()?;
            let active_penalty_secs = fields.next()?.trim().parse::<u64>().ok()?;
            Some(RateLimitState {
                current_hits,
                period_secs,
                active_penalty_secs,
            })
        })
        .collect()
}

fn header_ci<'a>(headers: &'a HashMap<String, String>, key: &str) -> Option<&'a str> {
    let target = key.to_ascii_lowercase();
    headers
        .iter()
        .find(|(k, _)| k.to_ascii_lowercase() == target)
        .map(|(_, v)| v.as_str())
}

#[derive(Debug, Default)]
pub struct DynamicRateLimiter {
    buckets: HashMap<String, BucketState>,
}

impl DynamicRateLimiter {
    pub fn new() -> Self {
        Self::default()
    }

    fn prune(state: &mut BucketState, now_ms: u64) {
        let max_period_ms = state
            .rules
            .iter()
            .map(|r| r.period_secs.saturating_mul(1_000))
            .max()
            .unwrap_or(60_000);
        let cutoff = now_ms.saturating_sub(max_period_ms);
        while let Some(&oldest) = state.timestamps_ms.front() {
            if oldest <= cutoff {
                state.timestamps_ms.pop_front();
            } else {
                break;
            }
        }
    }

    /// Rejects a request before it would violate any known rule window or active penalty.
    pub fn check_at(&mut self, bucket: &str, now_ms: u64) -> Result<(), RateLimitEvent> {
        let Some(state) = self.buckets.get_mut(bucket) else {
            return Ok(());
        };

        if state.blocked_until_ms > now_ms {
            return Err(RateLimitEvent {
                bucket: bucket.to_string(),
                retry_after_ms: state.blocked_until_ms - now_ms,
                remaining: 0,
            });
        }

        Self::prune(state, now_ms);

        let mut max_wait_ms: u64 = 0;
        for rule in &state.rules {
            let period_ms = rule.period_secs.saturating_mul(1_000);
            let window_start = now_ms.saturating_sub(period_ms);
            let in_window: Vec<u64> = state
                .timestamps_ms
                .iter()
                .copied()
                .filter(|&ts| ts > window_start)
                .collect();

            if in_window.len() as u32 >= rule.max_hits {
                let release_idx = in_window.len() - rule.max_hits as usize;
                let oldest_relevant = in_window[release_idx];
                let wait = oldest_relevant
                    .saturating_add(period_ms)
                    .saturating_sub(now_ms);
                if wait > max_wait_ms {
                    max_wait_ms = wait.max(50);
                }
            }
        }

        if max_wait_ms > 0 {
            return Err(RateLimitEvent {
                bucket: bucket.to_string(),
                retry_after_ms: max_wait_ms,
                remaining: 0,
            });
        }

        Ok(())
    }

    pub fn record_request_at(&mut self, bucket: &str, now_ms: u64) {
        let state = self.buckets.entry(bucket.to_string()).or_default();
        state.timestamps_ms.push_back(now_ms);
        Self::prune(state, now_ms);
    }

    /// Parses GGG `X-Rate-Limit-*` and `Retry-After` headers and updates backoff state.
    pub fn record_response_at(
        &mut self,
        bucket: &str,
        status: u16,
        headers: &HashMap<String, String>,
        now_ms: u64,
    ) -> Option<RateLimitEvent> {
        let state = self.buckets.entry(bucket.to_string()).or_default();

        let rule_names: Vec<String> = header_ci(headers, "x-rate-limit-rules")
            .map(|raw| {
                raw.split(',')
                    .map(|s| s.trim().to_ascii_lowercase())
                    .filter(|s| !s.is_empty())
                    .collect()
            })
            .unwrap_or_else(|| vec!["ip".to_string()]);

        let mut parsed_rules = Vec::new();
        let mut max_penalty_secs: u64 = 0;
        let mut min_remaining: Option<u32> = None;

        for rule_name in rule_names {
            let limit_key = format!("x-rate-limit-{rule_name}");
            let state_key = format!("x-rate-limit-{rule_name}-state");

            let rules = header_ci(headers, &limit_key)
                .map(parse_rule_triplets)
                .unwrap_or_default();
            let states = header_ci(headers, &state_key)
                .map(parse_state_triplets)
                .unwrap_or_default();

            for (idx, rule) in rules.iter().enumerate() {
                if let Some(st) = states.get(idx) {
                    if st.active_penalty_secs > max_penalty_secs {
                        max_penalty_secs = st.active_penalty_secs;
                    }
                    let rem = rule.max_hits.saturating_sub(st.current_hits);
                    min_remaining = Some(min_remaining.map_or(rem, |prev| prev.min(rem)));
                }
            }

            parsed_rules.extend(rules);
        }

        if !parsed_rules.is_empty() {
            state.rules = parsed_rules;
        }
        state.remaining_hint = min_remaining;

        let retry_after_secs = header_ci(headers, "retry-after")
            .and_then(|v| v.trim().parse::<u64>().ok())
            .unwrap_or(0);

        if status == 429 || max_penalty_secs > 0 || retry_after_secs > 0 {
            let wait_secs = retry_after_secs
                .max(max_penalty_secs)
                .max(if status == 429 { 10 } else { 0 });
            let wait_ms = wait_secs.saturating_mul(1_000);
            if wait_ms > 0 {
                state.blocked_until_ms = state.blocked_until_ms.max(now_ms.saturating_add(wait_ms));
                return Some(RateLimitEvent {
                    bucket: bucket.to_string(),
                    retry_after_ms: wait_ms,
                    remaining: 0,
                });
            }
        }

        None
    }

    pub fn remaining(&self, bucket: &str) -> Option<u32> {
        self.buckets.get(bucket).and_then(|s| s.remaining_hint)
    }
}
