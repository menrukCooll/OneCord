use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum LoggedEventKind { Deleted, Edited }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggedMessageRecord {
    pub message_id: String,
    pub channel_id: String,
    pub guild_id: Option<String>,
    pub author_tag: String,
    pub timestamp_ms: u64,
    pub kind: LoggedEventKind,
    pub content: String,
    pub previous_content: Option<String>,
}

#[derive(Debug)]
pub struct BoundedMessageCache {
    limit: usize,
    entries: VecDeque<LoggedMessageRecord>,
}

impl BoundedMessageCache {
    pub fn new(limit: usize) -> Self {
        let cap = limit.max(50);
        Self { limit: cap, entries: VecDeque::with_capacity(cap.min(256)) }
    }
    pub fn push(&mut self, record: LoggedMessageRecord) {
        if self.entries.len() >= self.limit { self.entries.pop_front(); }
        self.entries.push_back(record);
    }
    pub fn len(&self) -> usize { self.entries.len() }
    pub fn is_empty(&self) -> bool { self.entries.is_empty() }
}
