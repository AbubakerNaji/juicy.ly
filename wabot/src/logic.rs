//! Decides who gets a reply and when. No network, so it can be tested.
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};

const KEEP: usize = 30;
const MAX_CHARS: usize = 4000;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Turn {
    pub mine: bool,
    pub text: String,
}

pub struct Limits {
    pub delay: u64,
    pub per_chat_hour: usize,
    pub per_day: usize,
    pub quiet: u64,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct State {
    pub chats: HashMap<String, VecDeque<Turn>>,
    /// Chat -> (first waiting message, latest waiting message), unix seconds.
    #[serde(skip)]
    waiting: HashMap<String, (u64, u64)>,
    quiet_until: HashMap<String, u64>,
    sent: VecDeque<(u64, String)>,
}

impl State {
    fn push(&mut self, chat: &str, mine: bool, text: &str) {
        let turns = self.chats.entry(chat.into()).or_default();
        turns.push_back(Turn { mine, text: text.chars().take(MAX_CHARS).collect() });
        while turns.len() > KEEP {
            turns.pop_front();
        }
    }

    pub fn incoming(&mut self, chat: &str, text: &str, now: u64) {
        self.push(chat, false, text);
        self.waiting.entry(chat.into()).or_insert((now, now)).1 = now;
    }

    /// The owner answered from their phone: drop our reply and stay quiet.
    pub fn owner_replied(&mut self, chat: &str, text: &str, now: u64, limits: &Limits) {
        self.push(chat, true, text);
        self.waiting.remove(chat);
        self.quiet_until.insert(chat.into(), now + limits.quiet);
    }

    /// The next chat that is due. Taking it removes it from the queue.
    pub fn next_due(&mut self, now: u64, limits: &Limits) -> Option<String> {
        while self.sent.front().is_some_and(|(t, _)| t + 86_400 <= now) {
            self.sent.pop_front();
        }
        self.quiet_until.retain(|_, until| *until > now);
        let quiet = &self.quiet_until;
        self.waiting.retain(|chat, _| !quiet.contains_key(chat));
        if self.sent.len() >= limits.per_day {
            self.waiting.clear();
            return None;
        }
        if self.sent.back().is_some_and(|(t, _)| now < t + limits.delay) {
            return None;
        }
        // Wait for a pause in their typing, but never more than three delays.
        let chat = self
            .waiting
            .iter()
            .filter(|(_, (first, last))| now >= (last + limits.delay).min(first + 3 * limits.delay))
            .min_by_key(|(_, (first, _))| *first)
            .map(|(chat, _)| chat.clone())?;
        self.waiting.remove(&chat);
        let recent = self.sent.iter().filter(|(t, c)| *c == chat && t + 3600 > now).count();
        (recent < limits.per_chat_hour).then_some(chat)
    }

    /// True while no newer message or owner reply arrived since `next_due`.
    pub fn still_wanted(&self, chat: &str) -> bool {
        !self.waiting.contains_key(chat) && !self.quiet_until.contains_key(chat)
    }

    pub fn sent(&mut self, chat: &str, text: &str, now: u64) {
        self.push(chat, true, text);
        self.sent.push_back((now, chat.into()));
    }

    /// History for the API: starts with their message, same-side turns merged.
    pub fn history(&self, chat: &str) -> Vec<Turn> {
        let mut out: Vec<Turn> = Vec::new();
        for turn in self.chats.get(chat).into_iter().flatten() {
            match out.last_mut() {
                Some(last) if last.mine == turn.mine => {
                    last.text.push('\n');
                    last.text.push_str(&turn.text);
                }
                None if turn.mine => {}
                _ => out.push(turn.clone()),
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const L: Limits = Limits { delay: 30, per_chat_hour: 2, per_day: 3, quiet: 600 };

    #[test]
    fn waits_then_groups_messages() {
        let mut s = State::default();
        s.incoming("a", "hi", 1000);
        s.incoming("a", "are you there", 1020);
        assert_eq!(s.next_due(1049, &L), None);
        assert_eq!(s.next_due(1050, &L).as_deref(), Some("a"));
        assert_eq!(s.next_due(1051, &L), None);
        assert_eq!(s.history("a"), [Turn { mine: false, text: "hi\nare you there".into() }]);
    }

    #[test]
    fn a_constant_typer_still_gets_a_reply() {
        let mut s = State::default();
        for t in (1000..1090).step_by(10) {
            s.incoming("a", "x", t);
            assert_eq!(s.next_due(t, &L), None);
        }
        assert!(s.next_due(1090, &L).is_some());
    }

    #[test]
    fn thirty_seconds_between_different_people() {
        let mut s = State::default();
        s.incoming("a", "hi", 1000);
        s.incoming("b", "hi", 1001);
        assert_eq!(s.next_due(1040, &L).as_deref(), Some("a"));
        s.sent("a", "hey", 1041);
        assert_eq!(s.next_due(1070, &L), None);
        assert_eq!(s.next_due(1071, &L).as_deref(), Some("b"));
    }

    #[test]
    fn owner_reply_silences_only_that_chat() {
        let mut s = State::default();
        s.incoming("a", "hi", 1000);
        s.owner_replied("a", "I'm here", 1010, &L);
        s.incoming("a", "great", 1020);
        s.incoming("b", "hi", 1020);
        assert_eq!(s.next_due(1100, &L).as_deref(), Some("b"));
        assert_eq!(s.next_due(1200, &L), None);
        s.incoming("a", "later", 1700);
        assert_eq!(s.next_due(1730, &L).as_deref(), Some("a"));
    }

    #[test]
    fn limits_hold() {
        let mut s = State::default();
        let mut now = 1000;
        for (chat, ok) in [("a", true), ("a", true), ("a", false), ("b", true), ("c", false)] {
            s.incoming(chat, "hi", now);
            now += 40;
            let due = s.next_due(now, &L);
            assert_eq!(due.is_some(), ok, "{chat} at {now}");
            if ok {
                s.sent(chat, "yo", now);
            }
        }
        s.incoming("c", "next day", now + 90_000);
        assert!(s.next_due(now + 90_040, &L).is_some());
    }

    #[test]
    fn newer_message_cancels_a_draft_and_limits_survive_restart() {
        let mut s = State::default();
        s.incoming("a", "hi", 1000);
        s.next_due(1030, &L).unwrap();
        assert!(s.still_wanted("a"));
        s.incoming("a", "wait", 1031);
        assert!(!s.still_wanted("a"));
        for t in [1, 2, 3] {
            s.sent("a", "yo", 1040 + t);
        }
        let mut back: State = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
        back.incoming("b", "hi", 1100);
        assert_eq!(back.next_due(1200, &L), None);
    }
}
