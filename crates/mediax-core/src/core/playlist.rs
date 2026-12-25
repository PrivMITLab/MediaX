//! Playlist selection planning.

use crate::models::PlaylistEntry;

/// User selections over a fetched playlist.
#[derive(Debug, Clone, Default)]
pub struct PlaylistPlan {
    /// 1-based entry positions in playlist order.
    pub selected: Vec<usize>,
    /// Number of entries in the source playlist.
    pub total: usize,
}

impl PlaylistPlan {
    pub fn new(total: usize) -> Self {
        Self {
            selected: Vec::new(),
            total,
        }
    }

    /// Select every entry.
    pub fn select_all(&mut self) {
        self.selected = (1..=self.total).collect();
    }

    /// Clear the selection.
    pub fn deselect_all(&mut self) {
        self.selected.clear();
    }

    /// Toggle one entry (1-based).
    pub fn toggle(&mut self, position: usize) {
        if position == 0 || position > self.total {
            return;
        }
        if self.selected.contains(&position) {
            self.selected.retain(|p| *p != position);
        } else {
            self.selected.push(position);
            self.selected.sort_unstable();
        }
    }

    /// Select a closed range, e.g. 3..=7 (1-based, inclusive).
    pub fn select_range(&mut self, from: usize, to: usize) {
        if from == 0 || to < from || to > self.total {
            return;
        }
        for p in from..=to {
            if !self.selected.contains(&p) {
                self.selected.push(p);
            }
        }
        self.selected.sort_unstable();
    }

    /// Build the yt-dlp `--playlist-items` argument string (e.g. `1,3,5-8`).
    /// Consecutive positions are collapsed into ranges.
    pub fn playlist_items_arg(&self) -> Option<String> {
        if self.selected.is_empty() {
            return None;
        }
        let mut parts: Vec<String> = Vec::new();
        let sorted = {
            let mut s = self.selected.clone();
            s.sort_unstable();
            s.dedup();
            s
        };
        let mut run_start = sorted[0];
        let mut prev = sorted[0];
        for &p in sorted.iter().skip(1) {
            if p == prev + 1 {
                prev = p;
            } else {
                parts.push(run_item(run_start, prev));
                run_start = p;
                prev = p;
            }
        }
        parts.push(run_item(run_start, prev));
        Some(parts.join(","))
    }

    /// Number of selected items.
    pub fn selected_count(&self) -> usize {
        self.selected.len()
    }

    /// 0-based entry indices in playlist order for queueing individual videos.
    pub fn selected_indices(&self) -> Vec<usize> {
        let mut idx: Vec<usize> = self
            .selected
            .iter()
            .filter_map(|p| p.checked_sub(1))
            .collect();
        idx.sort_unstable();
        idx.dedup();
        idx
    }
}

fn run_item(a: usize, b: usize) -> String {
    if a == b {
        a.to_string()
    } else {
        format!("{}-{}", a, b)
    }
}

/// Remove duplicate entries by video id, keeping the first occurrence.
pub fn dedupe_entries(entries: Vec<PlaylistEntry>) -> (Vec<PlaylistEntry>, usize) {
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    let mut removed = 0;
    for e in entries {
        let key = if e.id.is_empty() {
            format!("url:{}", e.webpage_url.clone().unwrap_or_default())
        } else {
            e.id.clone()
        };
        if seen.insert(key) {
            out.push(e);
        } else {
            removed += 1;
        }
    }
    (out, removed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn select_all_and_range() {
        let mut plan = PlaylistPlan::new(10);
        plan.select_all();
        assert_eq!(plan.selected_count(), 10);
        plan.deselect_all();
        plan.select_range(3, 7);
        assert_eq!(plan.selected, vec![3, 4, 5, 6, 7]);
        assert_eq!(plan.playlist_items_arg().unwrap(), "3-7");
    }

    #[test]
    fn items_arg_collapses_runs() {
        let mut plan = PlaylistPlan::new(20);
        plan.select_range(1, 3);
        plan.toggle(5);
        plan.toggle(8);
        plan.toggle(9);
        plan.toggle(10);
        assert_eq!(plan.playlist_items_arg().unwrap(), "1-3,5,8-10");
    }

    #[test]
    fn toggle_semantics() {
        let mut plan = PlaylistPlan::new(5);
        plan.toggle(2);
        plan.toggle(4);
        assert_eq!(plan.selected, vec![2, 4]);
        plan.toggle(2);
        assert_eq!(plan.selected, vec![4]);
        plan.toggle(0); // ignored
        plan.toggle(6); // ignored
        assert_eq!(plan.selected, vec![4]);
    }

    #[test]
    fn empty_selection_has_no_arg() {
        let plan = PlaylistPlan::new(5);
        assert!(plan.playlist_items_arg().is_none());
    }

    #[test]
    fn dedupe() {
        let mk = |id: &str| PlaylistEntry {
            id: id.into(),
            title: "t".into(),
            ..Default::default()
        };
        let (out, removed) = dedupe_entries(vec![mk("a"), mk("b"), mk("a"), mk("c"), mk("b")]);
        assert_eq!(out.len(), 3);
        assert_eq!(removed, 2);
        assert_eq!(out[0].id, "a");
    }
}
