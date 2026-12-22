//! Hierarchy drop rules and search filtering.

use beton::GameObjectId;
use std::collections::HashSet;

/// Outcome of dropping `drag` onto `target` (or root when `target` is `None`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropAction {
    /// Reparent under `parent` (world pose baked).
    Reparent { child: GameObjectId, parent: GameObjectId },
    /// Make `child` a root.
    MakeRoot { child: GameObjectId },
    /// Rejected (self / cycle).
    Reject,
}

/// Decide what a hierarchy drag-drop should do.
///
/// `would_cycle(child, parent)` should return true when `parent` is `child` or a descendant.
pub fn drop_action(
    drag: GameObjectId,
    target: Option<GameObjectId>,
    would_cycle: impl Fn(GameObjectId, GameObjectId) -> bool,
) -> DropAction {
    match target {
        None => DropAction::MakeRoot { child: drag },
        Some(parent) if parent == drag => DropAction::Reject,
        Some(parent) if would_cycle(drag, parent) => DropAction::Reject,
        Some(parent) => DropAction::Reparent {
            child: drag,
            parent,
        },
    }
}

/// Row used by the hierarchy panel.
#[derive(Clone, Debug)]
pub struct HierRow {
    pub id: GameObjectId,
    pub name: String,
    pub depth: u32,
    pub has_children: bool,
}

/// Filter rows by case-insensitive name match, keeping ancestors of matches.
pub fn filter_rows(rows: &[HierRow], query: &str) -> Vec<HierRow> {
    let q = query.trim().to_ascii_lowercase();
    if q.is_empty() {
        return rows.to_vec();
    }
    let mut keep = HashSet::new();
    for (i, row) in rows.iter().enumerate() {
        if row.name.to_ascii_lowercase().contains(&q) {
            keep.insert(i);
            // Walk up by depth.
            let mut depth = row.depth;
            for j in (0..i).rev() {
                if rows[j].depth < depth {
                    keep.insert(j);
                    depth = rows[j].depth;
                    if depth == 0 {
                        break;
                    }
                }
            }
        }
    }
    rows.iter()
        .enumerate()
        .filter(|(i, _)| keep.contains(i))
        .map(|(_, r)| r.clone())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(n: u32) -> GameObjectId {
        GameObjectId::from_raw(n, 0)
    }

    #[test]
    fn drop_to_root_and_reject_cycle() {
        let a = id(1);
        let b = id(2);
        assert_eq!(
            drop_action(a, None, |_, _| false),
            DropAction::MakeRoot { child: a }
        );
        assert_eq!(
            drop_action(a, Some(a), |_, _| false),
            DropAction::Reject
        );
        assert_eq!(
            drop_action(a, Some(b), |child, parent| child == a && parent == b),
            DropAction::Reject
        );
        assert_eq!(
            drop_action(a, Some(b), |_, _| false),
            DropAction::Reparent {
                child: a,
                parent: b
            }
        );
    }

    #[test]
    fn filter_keeps_ancestors() {
        let rows = vec![
            HierRow {
                id: id(0),
                name: "Level".into(),
                depth: 0,
                has_children: true,
            },
            HierRow {
                id: id(1),
                name: "Hero".into(),
                depth: 1,
                has_children: false,
            },
            HierRow {
                id: id(2),
                name: "Prop".into(),
                depth: 1,
                has_children: false,
            },
        ];
        let filtered = filter_rows(&rows, "hero");
        assert_eq!(filtered.len(), 2);
        assert_eq!(filtered[0].name, "Level");
        assert_eq!(filtered[1].name, "Hero");
        assert!(filter_rows(&rows, "").len() == 3);
    }
}
