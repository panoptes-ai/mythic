// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md at the root of this repository.

//! The comparison owns its scroll positions and pins. The underlying link
//! inspector keeps its current visit, corrections and parked draft.
use super::*;
use model::freshness::{
    Branch, CLAIMS, Claim, Comparison, FIRST_EDIT, SECOND_EDIT, Snapshot, Target,
};

mod render;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(in super::super) enum Action {
    Enter,
    Exit,
    Select(Claim),
    Step(bool),
    Pane(bool),
    Switch(Branch),
    Pin,
    Finish,
    Edit,
    Gap,
    Empty,
    Load,
    Recover,
    Reset,
}

#[derive(PartialEq, Eq)]
enum Mode {
    Ready,
    Empty,
    Loading,
    Missing(Snapshot),
}

pub(super) struct Review {
    pub(super) visible: bool,
    model: Comparison,
    pub(super) branch: Branch,
    selected: Claim,
    pins: Vec<Target>,
    detail: bool,
    left: ScrollHandle,
    right: ScrollHandle,
    mode: Mode,
    loading: Option<gpui::Task<()>>,
    notice: &'static str,
}

impl Review {
    pub(super) fn new() -> Self {
        let mut model = Comparison::default();
        // A failed sample replay leaves a fenced track and a recovery action.
        if model.append(FIRST_EDIT).is_err() {
            model.missing_suffix(Branch::Retry);
        }
        Self {
            visible: true,
            model,
            branch: Branch::Retry,
            selected: Claim::Deadline,
            pins: Vec::new(),
            detail: false,
            left: ScrollHandle::new(),
            right: ScrollHandle::new(),
            mode: Mode::Ready,
            loading: None,
            notice: "Dispatch · Sample project",
        }
    }

    fn snapshot(&self) -> Option<Snapshot> {
        (self.mode == Mode::Ready)
            .then(|| self.model.snapshot(self.branch).ok())
            .flatten()
    }

    pub(super) fn available(&self, action: Action) -> bool {
        if matches!(self.mode, Mode::Missing(_)) {
            return matches!(action, Action::Recover | Action::Reset | Action::Exit);
        }
        match action {
            Action::Finish | Action::Edit => self.model.snapshot(Branch::Retry).is_ok_and(|s| {
                if action == Action::Finish {
                    s.analyzed != s.latest.source
                } else {
                    s.latest == FIRST_EDIT
                }
            }),
            _ => true,
        }
    }

    fn lose_suffix(&mut self) {
        // The sample's only mutable source is retry. Save the verified high
        // water mark, never the in-flight work or a derived render tree.
        if let Ok(prefix) = self.model.snapshot(Branch::Retry) {
            self.model.missing_suffix(self.branch);
            self.mode = Mode::Missing(prefix);
        }
    }

    fn recover(&mut self) {
        if let Mode::Missing(prefix) = self.mode {
            let mut replay = Comparison::default();
            for edit in [FIRST_EDIT, SECOND_EDIT] {
                if replay.append(edit).is_err() {
                    return;
                }
                if edit.source == prefix.analyzed
                    && !replay
                        .begin(Branch::Retry)
                        .is_some_and(|work| replay.finish(work))
                {
                    return;
                }
                if edit == prefix.latest {
                    break;
                }
            }
            if replay.snapshot(Branch::Retry) != Ok(prefix) {
                return;
            }
            self.model = replay;
        }
        self.mode = Mode::Ready;
    }

    fn position(&self) -> usize {
        CLAIMS
            .iter()
            .position(|&c| c == self.selected)
            .unwrap_or_default()
    }

    pub(super) fn focus<'a>(&self, t: &'a Trace, w: &Window) -> &'a FocusHandle {
        if self.snapshot().is_none() {
            return &t.retry;
        }
        if narrow(w) && self.detail {
            return t.ghost_focus(Act::Pin).unwrap_or(&t.selected);
        }
        &t.selected
    }

    pub(super) fn cancel(&mut self) {
        self.model.cancel(self.branch);
        self.loading = None;
        if self.mode == Mode::Loading {
            self.mode = Mode::Ready;
        }
    }

    pub(super) fn leave(&mut self) {
        self.cancel();
        self.visible = false;
    }

    pub(super) fn key(&self, event: &KeyDownEvent, inspector: bool, w: &Window) -> Option<Act> {
        let k = &event.keystroke;
        if k.key == "tab" {
            return Some(Act::Tab(k.modifiers.shift));
        }
        if k.modifiers.modified() {
            return None;
        }
        let detail = inspector || narrow(w) && self.detail;
        Some(Act::Compare(match k.key.as_str() {
            "escape" if detail && self.snapshot().is_some() => Action::Pane(false),
            "escape" => Action::Exit,
            _ if self.snapshot().is_none() => return None,
            "f6" => Action::Pane(!detail),
            "up" | "down" => Action::Step(k.key == "down"),
            "b" if !event.is_held => Action::Switch(self.branch.other()),
            "p" if !event.is_held => Action::Pin,
            _ => return None,
        }))
    }

    fn toggle_pin(&mut self) {
        let Some(snapshot) = self.snapshot() else {
            return;
        };
        let target = snapshot.evidence(self.selected).target;
        if self.pins.contains(&target) {
            self.pins.retain(|&pin| pin != target);
            self.notice = "Revision unpinned";
        } else {
            // Only the fixed sample's five claims and two edits are reachable.
            self.pins.push(target);
            self.notice = "Revision pinned";
        }
    }
}

impl Trace {
    pub(super) fn comparison(&self) -> Option<&Review> {
        self.review.as_deref().filter(|r| r.visible)
    }

    pub(super) fn update_review(
        &mut self,
        action: Action,
        in_detail: bool,
        w: &mut Window,
        cx: &mut Context<FoundationView>,
    ) {
        let Some(r) = self.review.as_deref_mut().filter(|r| r.visible) else {
            return;
        };
        if !r.available(action) {
            return;
        }
        r.cancel();
        r.notice = "Dispatch · Sample project";
        match action {
            Action::Enter | Action::Exit => return,
            Action::Select(claim) => {
                r.selected = claim;
                r.detail = narrow(w);
            }
            Action::Step(forward) => {
                let index = step(
                    r.position(),
                    CLAIMS.len(),
                    if forward { "down" } else { "up" },
                );
                if let Some(&claim) = CLAIMS.get(index) {
                    r.selected = claim;
                }
                r.detail = in_detail || narrow(w) && r.detail;
                r.left.scroll_to_item(index + 2 + usize::from(index >= 2));
            }
            Action::Pane(detail) => r.detail = detail,
            Action::Switch(branch) => {
                r.detail = in_detail || narrow(w) && r.detail;
                r.branch = branch;
                r.mode = Mode::Ready;
            }
            Action::Pin => {
                r.toggle_pin();
                return;
            }
            Action::Edit => {
                r.branch = Branch::Retry;
                r.mode = Mode::Ready;
                r.notice = match r.model.append(SECOND_EDIT) {
                    Ok(true) => "Working edit · Held at main r2",
                    Ok(false) => "Already at retry r5",
                    Err(_) => "History incomplete",
                };
            }
            Action::Gap => r.lose_suffix(),
            Action::Empty => r.mode = Mode::Empty,
            Action::Reset => {
                *r = Review::new();
                for section in [
                    Section::ComparisonSource,
                    Section::Impact,
                    Section::ComparisonHistory,
                ] {
                    if !self.open.contains(&section) {
                        self.open.push(section);
                    }
                }
            }
            Action::Recover => r.recover(),
            Action::Load => {
                r.mode = Mode::Loading;
                self.links.invalidate();
                let visit = self.links.inspection();
                let delay = cx
                    .background_executor()
                    .timer(std::time::Duration::from_millis(1100));
                r.loading = Some(cx.spawn_in(w, async move |v, cx| {
                    delay.await;
                    let _ = v.update_in(cx, |v, w, cx| {
                        let Some(t) = v.architecture.as_deref_mut().and_then(State::trace_mut)
                        else {
                            return;
                        };
                        if t.links.sample().is_none() || !t.links.is_current(&visit) {
                            return;
                        }
                        let Some(r) = t
                            .review
                            .as_deref_mut()
                            .filter(|r| r.visible && r.mode == Mode::Loading)
                        else {
                            return;
                        };
                        r.mode = Mode::Ready;
                        t.links.invalidate();
                        t.fallback(w).focus(w, cx);
                        cx.notify();
                    });
                }));
            }
            Action::Finish => {
                r.branch = Branch::Retry;
                r.mode = Mode::Ready;
                let Some(work) = r.model.begin(r.branch) else {
                    return;
                };
                self.links.invalidate();
                let visit = self.links.inspection();
                cx.on_next_frame(w, move |v, _, cx| {
                    let Some(t) = v.architecture.as_deref_mut().and_then(State::trace_mut) else {
                        return;
                    };
                    if t.links.sample().is_none() || !t.links.is_current(&visit) {
                        return;
                    }
                    let Some(r) = t.review.as_deref_mut().filter(|r| r.visible) else {
                        return;
                    };
                    if r.branch == work.input().source.branch && r.model.finish(work) {
                        r.notice = "Analysis finished · Test evidence unchanged";
                        t.links.invalidate();
                        cx.notify();
                    }
                });
            }
        }
        if r.snapshot().is_some() && r.detail {
            self.ghost_focus(Act::Pin)
                .unwrap_or(&self.selected)
                .focus(w, cx);
        } else {
            self.fallback(w).focus(w, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recovery_keeps_the_inspected_revision_and_rejects_old_work() {
        let mut r = Review::new();
        let done = r.model.begin(r.branch).unwrap();
        assert!(r.model.finish(done));
        r.model.append(SECOND_EDIT).unwrap();
        let pending = r.model.begin(r.branch).unwrap();
        let verified = r.snapshot();
        r.toggle_pin();
        r.selected = Claim::Check;
        r.lose_suffix();
        assert!(r.snapshot().is_none());
        assert!(!r.available(Action::Edit));
        r.recover();
        assert_eq!(r.snapshot(), verified);
        assert_eq!(r.selected, Claim::Check);
        assert_eq!(r.pins, [Target::Working(SECOND_EDIT.source)]);
        assert!(!r.model.finish(pending));
        assert!(r.available(Action::Finish));
        assert!(!r.available(Action::Edit));
    }

    #[test]
    fn a_gap_on_the_other_branch_does_not_roll_back_retry() {
        let mut r = Review::new();
        r.model.append(SECOND_EDIT).unwrap();
        let done = r.model.begin(r.branch).unwrap();
        assert!(r.model.finish(done));
        let retry = r.snapshot();
        r.branch = Branch::KeepTime;
        let alternative = r.snapshot();
        r.lose_suffix();
        r.recover();
        assert_eq!(r.snapshot(), alternative);
        assert_eq!(r.model.snapshot(Branch::Retry).ok(), retry);
        assert!(!r.available(Action::Finish));
    }

    #[test]
    fn leaving_cancels_the_analysis_but_keeps_the_exact_pin() {
        let mut r = Review::new();
        let work = r.model.begin(r.branch).unwrap();
        r.toggle_pin();
        r.leave();
        r.visible = true;
        assert!(!r.model.finish(work));
        r.branch = Branch::KeepTime;
        r.toggle_pin();
        r.branch = Branch::Retry;
        r.toggle_pin();
        assert_eq!(
            r.pins,
            [r.model
                .snapshot(Branch::KeepTime)
                .unwrap()
                .evidence(Claim::Deadline)
                .target]
        );
    }
}
