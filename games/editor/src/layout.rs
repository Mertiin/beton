use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use zgui::prelude::*;

#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Layout {
    pub left: f32,
    pub right: f32,
    pub bottom: f32,
    pub console: bool,
}

impl Default for Layout {
    fn default() -> Self {
        Self {
            left: 228.,
            right: 304.,
            bottom: 172.,
            console: false,
        }
    }
}

#[derive(Clone, Copy)]
pub enum Edge {
    Left,
    Right,
    Bottom,
}

impl Layout {
    fn path() -> Option<PathBuf> {
        std::env::var_os("LOCALAPPDATA")
            .map(|dir| PathBuf::from(dir).join("Beton/editor-layout.json"))
    }

    fn bounded(mut self) -> Self {
        self.left = self.left.clamp(160., 380.);
        self.right = self.right.clamp(240., 460.);
        self.bottom = self.bottom.clamp(88., 360.);
        self
    }

    pub fn load() -> Self {
        Self::path()
            .and_then(|path| std::fs::read(path).ok())
            .and_then(|bytes| serde_json::from_slice::<Self>(&bytes).ok())
            .unwrap_or_default()
            .bounded()
    }

    pub fn save(self) {
        if let Some(path) = Self::path() {
            if let Err(e) = std::fs::create_dir_all(path.parent().unwrap())
                .and_then(|_| std::fs::write(path, serde_json::to_vec(&self)?))
            {
                eprintln!("Could not save editor layout: {e}");
            }
        }
    }

    fn drag(mut self, edge: Edge, dx: f32, dy: f32) -> Self {
        match edge {
            Edge::Left => self.left += dx,
            Edge::Right => self.right -= dx,
            Edge::Bottom => self.bottom -= dy,
        }
        self.bounded()
    }
}

pub fn splitter(layout: RwSignal<Layout>, edge: Edge) -> impl IntoView {
    let start = RwSignal::new(None::<(Layout, f32, f32)>);
    let class = if matches!(edge, Edge::Bottom) {
        "split horizontal"
    } else {
        "split vertical"
    };
    view! {
        control(class = class,
            on:pointer_down = move |cx: &mut EventCx<'_, events::PointerDown>| {
                start.set(Some((layout.get_untracked(), cx.position.x.0, cx.position.y.0)));
                cx.capture_pointer();
            },
            on:pointer_move = move |cx: &mut EventCx<'_, events::PointerMove>| {
                if let Some((initial, x, y)) = start.get_untracked() {
                    layout.set(initial.drag(edge, cx.position.x.0 - x, cx.position.y.0 - y));
                }
            },
            on:pointer_up = move |cx: &mut EventCx<'_, events::PointerUp>| {
                start.set(None);
                cx.release_pointer();
                layout.get_untracked().save();
            }
        ) {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn splitters_follow_the_pointer_and_stay_bounded() {
        let l = Layout::default();
        assert_eq!(l.drag(Edge::Left, 10., 0.).left, l.left + 10.);
        assert_eq!(l.drag(Edge::Right, 10., 0.).right, l.right - 10.);
        assert_eq!(l.drag(Edge::Bottom, 0., -10.).bottom, l.bottom + 10.);
        assert_eq!(l.drag(Edge::Bottom, 0., 999.).bottom, 88.);
    }
}
