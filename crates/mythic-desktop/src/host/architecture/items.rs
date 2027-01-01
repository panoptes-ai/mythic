// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md at the root of this repository.

use super::*;
use Item::*;

pub(super) fn owner_name(owner: Owner) -> &'static str {
    match owner {
        Owner::Spool => "Spool",
        Owner::Gateway => "Gateway",
        Owner::Relay => "Relay",
    }
}

pub(super) fn status(state: Status) -> &'static str {
    match state {
        Status::Accepted => "Accepted",
        Status::Proposed => "Proposed",
        Status::Suggested => "Suggested",
        Status::Replaced => "Replaced",
        Status::Original => "Original",
        Status::Chosen => "Your choice",
        Status::Earlier => "Earlier choice",
    }
}

pub(super) fn version(item: Item) -> String {
    match item {
        Suggestion(id) => format!("Draft {} · r1", id.number()),
        _ => item.record().map_or_else(
            || "Simulated · r1".to_owned(),
            |(id, r)| format!("{id} · r{r}"),
        ),
    }
}

pub(super) fn icon(item: Item) -> Icon {
    match item {
        Gateway | FirstScan => Icon::Gateway,
        Relay | Agent | Expiry => Icon::Apps,
        Dispatch => Icon::Layers,
        Review | Queue => Icon::Spool,
        Include => Icon::Code,
        Transfer => Icon::Pulse,
        Replaced => Icon::Clock,
        Incoming => Icon::Branch,
        Suggestion(_) => Icon::Edit,
    }
}

pub(super) fn source(item: Item) -> &'static str {
    match item {
        FirstScan => "First code scan",
        Replaced | Include => "Code scan",
        Transfer => "Test event",
        Agent => "Agent suggestion",
        Incoming => "Simulated suggestion",
        Suggestion(_) => "Your suggestion",
        _ => "Code review",
    }
}

pub(super) fn entry(item: Item) -> (&'static str, &'static str) {
    match item {
        Gateway => ("Gateway", "Component"),
        Relay => ("Relay", "Application"),
        Dispatch => ("Dispatch", "System"),
        FirstScan => ("Why Gateway came up", "main.c:2"),
        Replaced => ("Gateway", "Replaced"),
        Agent => ("Why the agent picked Relay", "Agent"),
        Review => ("Spool", "Code review"),
        Queue => ("Adding a job", "enqueue()"),
        Include => ("Queue header", "queue.h:1"),
        Transfer => ("Gateway sent a job", "Event 7"),
        Expiry => ("When jobs expire", "Relay"),
        Incoming => ("Gateway", "New suggestion"),
        Suggestion(_) => ("Your suggestion", ""),
    }
}

pub(super) fn related(item: Item) -> &'static [Item] {
    match item {
        Review => &[Expiry, Agent, Queue, Relay],
        Agent => &[Review, Expiry],
        FirstScan => &[Replaced, Agent, Review],
        Replaced => &[Review],
        Include => &[],
        Transfer => &[Review, Queue],
        Expiry => &[Review, Agent, Dispatch],
        Queue => &[Relay],
        Gateway => &[Relay, Dispatch],
        Relay => &[Gateway, Dispatch, Queue],
        Dispatch => &[Gateway, Relay, Expiry],
        Incoming | Suggestion(_) => &[Review],
    }
}

pub(super) fn evidence(item: Item) -> &'static [Item] {
    match item {
        Review | Incoming => &[FirstScan, Transfer],
        Agent | Replaced => &[FirstScan],
        FirstScan | Transfer | Queue => &[Include],
        Include => &[Transfer, FirstScan],
        Gateway => &[Transfer, FirstScan],
        Suggestion(_) => &[Transfer],
        _ => &[],
    }
}

impl State {
    pub(super) fn who(&self, item: Item) -> &'static str {
        self.map.owner(item).map_or("", owner_name)
    }

    pub(super) fn title(&self, item: Item) -> &'static str {
        match item {
            Review | Suggestion(_) => match self.map.owner(item) {
                Some(Owner::Relay) => "Jobs wait in Relay",
                Some(Owner::Gateway) => "Jobs wait in Gateway",
                _ => "Jobs wait in Spool",
            },
            Agent => "Could jobs wait in Relay?",
            FirstScan => "Could jobs wait in Gateway?",
            Replaced => "Why we ruled out Gateway",
            Transfer => "One job reached Spool",
            Include => "Does Gateway send jobs to Spool?",
            Expiry => "When do jobs expire?",
            Queue => "How do jobs enter the queue?",
            Gateway => "Gateway passes jobs along",
            Relay => "What does Relay do?",
            Dispatch => "Where does Relay fit?",
            Incoming => "Does Gateway keep a copy?",
        }
    }

    pub(super) fn explanation(&self, item: Item) -> gpui::SharedString {
        match item {
            Review => "The reviewer says this is where jobs wait.".into(),
            Agent => "An agent pointed to Relay’s time limit.".into(),
            Replaced => "The scan found a reference to queue.h.".into(),
            Incoming => "An agent thinks Gateway might keep a copy.".into(),
            _ => format!("Your suggestion · {}", version(item)).into(),
        }
    }

    pub(super) fn summary(&self, item: Item) -> gpui::SharedString {
        match item {
            Review => "Gateway just passes the job along. According to the review, Spool stores it and Relay decides when it expires.",
            Agent => "An agent pointed to Relay’s time limit. But deciding when a job expires and storing that job are two different tasks.",
            FirstScan => "Gateway includes queue.h. That tells us it knows about the queue, but it doesn’t tell us where jobs wait.",
            Replaced => "The first scan pointed to Gateway because it includes queue.h. A reviewer clarified that Gateway only forwards requests. Spool holds the jobs.",
            Transfer => "The test recorded one job going from Gateway to Spool. It didn’t measure how long the job waited.",
            Include => "The scan found a link to the queue header. To see a job actually make the trip, open the test event below.",
            Expiry => "Relay sets the time limit. The proposal gives undelivered jobs one day. We haven’t seen a test that confirms when they expire.",
            Queue => "Spool provides the queue. The header declares enqueue, but we don’t have the code that runs it.",
            Gateway => "Gateway and Spool are both part of Relay. In the test, Gateway sent a job to Spool.",
            Relay => "Relay is the app that handles jobs. Gateway sends them to Spool, and Relay decides when they expire.",
            Dispatch => "Dispatch is the larger system. It includes the Relay app, which brings Gateway and Spool together.",
            Incoming => "An agent suggests that Gateway keeps jobs until Spool confirms delivery. We have no new test results to check that idea.",
            Suggestion(_) => {
                let Some(note) = self.map.note(item) else { return "Suggestion unavailable.".into() };
                return format!("You suggested {} instead of {}.", self.who(item), self.who(note.target)).into();
            }
        }.into()
    }

    fn matches(&self, item: Item, query: &str) -> bool {
        let keywords = match item {
            Expiry => "expiry policy time limit",
            FirstScan | Include | Replaced => "north/main.c:2 north/queue.h:1 include",
            Transfer => "event 7",
            _ => "",
        };
        let (name, hint) = entry(item);
        let file = item.document().map_or("", |doc| doc.0);
        let topic = if self.map.owner(item).is_some() {
            "retention queue storage"
        } else {
            ""
        };
        let id = version(item);
        let fields = [
            self.title(item),
            source(item),
            status(self.map.status(item)),
            name,
            hint,
            &id,
            file,
            keywords,
            topic,
        ];
        matches_fields(query, &fields)
    }

    pub(in super::super) fn filter(&mut self, text: &str) {
        if self.dialog != Some(Dialog::Search) {
            return;
        }
        let query = text.trim();
        self.rows = self
            .map
            .items()
            .filter(|&i| query.is_empty() || self.matches(i, query))
            .collect();
        self.cursor = 0;
        self.list.scroll_to_top_of_item(0);
    }
}

// Search the fixed English labels and paths. No source bytes or private notes
// enter the search index. "23 r1" and "23 · r1" resolve the same revision.
fn matches_fields(query: &str, fields: &[&str]) -> bool {
    query.split_whitespace().all(|word| {
        fields.iter().any(|field| {
            field
                .as_bytes()
                .windows(word.len())
                .any(|part| part.eq_ignore_ascii_case(word.as_bytes()))
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_distinguishes_revisions_without_requiring_the_separator() {
        assert!(matches_fields("23 R1", &[&version(FirstScan)]));
        assert!(!matches_fields("23 r1", &[&version(Replaced)]));
        assert!(matches_fields(
            "GATEWAY main.c",
            &["Gateway", "north/main.c:2"]
        ));
        assert!(!matches_fields("東京", &["north/main.c:2"]));
    }

    #[test]
    fn review_links_reach_every_exact_record_and_name_each_step() {
        let map = Map::<()>::default();
        let mut todo = vec![Review];
        let mut seen = Vec::new();
        while let Some(i) = todo.pop() {
            if seen.contains(&i) {
                continue;
            }
            seen.push(i);
            let (name, hint) = entry(i);
            assert!(!name.is_empty() && !hint.is_empty());
            todo.extend(related(i));
            todo.extend(evidence(i));
        }
        assert!(map.items().all(|i| seen.contains(&i)));
        assert!(evidence(Review).contains(&FirstScan));
        assert!(evidence(Include).contains(&Transfer));
        assert!(related(Gateway).contains(&Relay));
        assert!(related(Relay).contains(&Dispatch));
    }
}
