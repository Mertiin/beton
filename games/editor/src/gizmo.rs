//! Scene-view transform tools: move / rotate / scale handles + snap.

use beton::Vec3;

/// Active transform tool.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ToolMode {
    #[default]
    Move,
    Rotate,
    Scale,
}

/// Which handle is under the cursor / being dragged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Handle {
    MoveX,
    MoveY,
    MoveFree,
    Rotate,
    ScaleX,
    ScaleY,
    ScaleUniform,
}

/// World-space layout of gizmo handles for the selected object.
#[derive(Clone, Copy, Debug)]
pub struct GizmoLayout {
    pub center: Vec3,
    pub axis_len: f32,
    pub hit_radius: f32,
}

impl GizmoLayout {
    /// Build a layout that stays roughly constant on screen for `cam_height`.
    pub fn for_camera(center: Vec3, cam_height: f32) -> Self {
        let axis_len = (cam_height * 0.08).clamp(12.0, 80.0);
        Self {
            center,
            axis_len,
            hit_radius: axis_len * 0.22,
        }
    }

    /// Pick the nearest handle under a world-space pointer, if any.
    pub fn hit_test(&self, mode: ToolMode, world: Vec3) -> Option<Handle> {
        let dx = world.x - self.center.x;
        let dy = world.y - self.center.y;
        let r = self.hit_radius;
        match mode {
            ToolMode::Move => {
                let free = dx * dx + dy * dy < (r * 0.7).powi(2);
                if free {
                    return Some(Handle::MoveFree);
                }
                let on_x = dy.abs() < r && dx > 0.0 && dx < self.axis_len + r;
                let on_y = dx.abs() < r && dy > 0.0 && dy < self.axis_len + r;
                if on_x && (!on_y || dx >= dy) {
                    Some(Handle::MoveX)
                } else if on_y {
                    Some(Handle::MoveY)
                } else {
                    None
                }
            }
            ToolMode::Rotate => {
                let dist = (dx * dx + dy * dy).sqrt();
                let ring = self.axis_len;
                if (dist - ring).abs() < r {
                    Some(Handle::Rotate)
                } else {
                    None
                }
            }
            ToolMode::Scale => {
                let on_x = dy.abs() < r && dx > 0.0 && dx < self.axis_len + r;
                let on_y = dx.abs() < r && dy > 0.0 && dy < self.axis_len + r;
                let uni = dx * dx + dy * dy < (r * 0.7).powi(2);
                if uni {
                    Some(Handle::ScaleUniform)
                } else if on_x && (!on_y || dx >= dy) {
                    Some(Handle::ScaleX)
                } else if on_y {
                    Some(Handle::ScaleY)
                } else {
                    None
                }
            }
        }
    }
}

/// Snap helpers used while dragging.
pub fn snap_pos(pos: Vec3, grid: f32, enabled: bool) -> Vec3 {
    if !enabled || grid <= 0.0 {
        return pos;
    }
    Vec3::new(
        (pos.x / grid).round() * grid,
        (pos.y / grid).round() * grid,
        pos.z,
    )
}

pub fn snap_rot(radians: f32, step_deg: f32, enabled: bool) -> f32 {
    if !enabled || step_deg <= 0.0 {
        return radians;
    }
    let step = step_deg.to_radians();
    (radians / step).round() * step
}

pub fn snap_scale(scale: [f32; 2], step: f32, enabled: bool) -> [f32; 2] {
    if !enabled || step <= 0.0 {
        return scale;
    }
    [
        ((scale[0] / step).round() * step).max(0.05),
        ((scale[1] / step).round() * step).max(0.05),
    ]
}

/// Apply a move-handle drag delta in world space.
pub fn apply_move(handle: Handle, pos: Vec3, delta: Vec3) -> Vec3 {
    match handle {
        Handle::MoveX => Vec3::new(pos.x + delta.x, pos.y, pos.z),
        Handle::MoveY => Vec3::new(pos.x, pos.y + delta.y, pos.z),
        Handle::MoveFree => Vec3::new(pos.x + delta.x, pos.y + delta.y, pos.z),
        _ => pos,
    }
}

/// Apply a rotate-handle drag. `start_angle` / `cur_angle` are atan2 of pointer relative to center.
pub fn apply_rotate(rotation: f32, start_angle: f32, cur_angle: f32) -> f32 {
    rotation + (cur_angle - start_angle)
}

/// Apply a scale-handle drag. `delta` is world pointer delta; `axis_len` normalizes sensitivity.
pub fn apply_scale(handle: Handle, scale: [f32; 2], delta: Vec3, axis_len: f32) -> [f32; 2] {
    let sens = 1.0 / axis_len.max(1.0);
    match handle {
        Handle::ScaleX => [((scale[0] + delta.x * sens).max(0.05)), scale[1]],
        Handle::ScaleY => [scale[0], (scale[1] + delta.y * sens).max(0.05)],
        Handle::ScaleUniform => {
            let d = (delta.x + delta.y) * 0.5 * sens;
            [(scale[0] + d).max(0.05), (scale[1] + d).max(0.05)]
        }
        _ => scale,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn move_handles_hit_at_various_zoom() {
        for height in [80.0_f32, 200.0, 600.0] {
            let layout = GizmoLayout::for_camera(Vec3::ZERO, height);
            assert_eq!(
                layout.hit_test(ToolMode::Move, Vec3::new(layout.axis_len * 0.5, 0.0, 0.0)),
                Some(Handle::MoveX)
            );
            assert_eq!(
                layout.hit_test(ToolMode::Move, Vec3::new(0.0, layout.axis_len * 0.5, 0.0)),
                Some(Handle::MoveY)
            );
            assert_eq!(
                layout.hit_test(ToolMode::Move, Vec3::ZERO),
                Some(Handle::MoveFree)
            );
            assert!(layout
                .hit_test(ToolMode::Move, Vec3::new(layout.axis_len * 3.0, layout.axis_len * 3.0, 0.0))
                .is_none());
        }
    }

    #[test]
    fn snap_rounds_pos_rot_scale() {
        let p = snap_pos(Vec3::new(17.0, -9.0, 0.0), 16.0, true);
        assert_eq!(p.x, 16.0);
        assert_eq!(p.y, -16.0);
        let r = snap_rot(20f32.to_radians(), 15.0, true);
        assert!((r.to_degrees() - 15.0).abs() < 0.01);
        let s = snap_scale([1.04, 0.96], 0.1, true);
        assert!((s[0] - 1.0).abs() < 1e-4);
        assert!((s[1] - 1.0).abs() < 1e-4);
        assert_eq!(snap_pos(Vec3::new(1.0, 1.0, 0.0), 16.0, false).x, 1.0);
    }
}
