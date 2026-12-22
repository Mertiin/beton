//! Minimal Game used for Play / edit camera; Session draws World sprites.

use beton::{integrate_velocities, Camera, Context, Game, GameObjectId, Projection, Sprite, Vec3};

use crate::gizmo::{GizmoLayout, Handle, ToolMode};

/// Scene (editor camera + gizmos) vs Game (runtime camera, no edit overlays).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ViewMode {
    #[default]
    Scene,
    Game,
}

/// Host that drives the camera and, in Play, runs registered component systems.
pub struct ScenePreview {
    /// Look-at center in world XY.
    pub cam_pos: Vec3,
    /// Orthographic visible height.
    pub cam_height: f32,
    /// Draw placeholders / selection / transform gizmos.
    pub gizmos: bool,
    /// When true, run built-in systems + plugin update.
    pub simulate: bool,
    /// Highlight this object in edit mode.
    pub selected: Option<GameObjectId>,
    /// Scene vs Game viewport.
    pub view_mode: ViewMode,
    /// Active transform tool.
    pub tool: ToolMode,
    /// Draw world grid.
    pub show_grid: bool,
    /// Snap while dragging gizmos.
    pub snap: bool,
    /// Plugin frame callback (`PluginVTable::update_raw`), set each frame by the host.
    pub plugin_update: Option<fn(*mut ()) -> bool>,
    /// Last plugin panic status.
    pub plugin_ok: bool,
    cam_drag: bool,
    cam_drag_px: [f32; 2],
}

impl ScenePreview {
    pub fn new() -> Self {
        Self {
            cam_pos: Vec3::ZERO,
            cam_height: 200.0,
            gizmos: true,
            simulate: false,
            selected: None,
            view_mode: ViewMode::Scene,
            tool: ToolMode::Move,
            show_grid: true,
            snap: true,
            plugin_update: None,
            plugin_ok: true,
            cam_drag: false,
            cam_drag_px: [0.0, 0.0],
        }
    }

    /// Push orthographic camera state into the frame context.
    pub fn apply_camera(&self, ctx: &mut Context<'_>) {
        *ctx.camera = Camera {
            eye: Vec3::new(self.cam_pos.x, self.cam_pos.y, 10.0),
            target: Vec3::new(self.cam_pos.x, self.cam_pos.y, 0.0),
            up: Vec3::Y,
            projection: Projection::Orthographic {
                height: self.cam_height,
                near: 0.1,
                far: 100.0,
            },
        };
    }

    /// Frame the camera on a world-space point.
    pub fn focus_on(&mut self, pos: Vec3) {
        self.cam_pos.x = pos.x;
        self.cam_pos.y = pos.y;
    }

    /// Gizmo layout for the current selection, if any.
    pub fn gizmo_layout(&self, center: Vec3) -> GizmoLayout {
        GizmoLayout::for_camera(center, self.cam_height)
    }
}

impl Default for ScenePreview {
    fn default() -> Self {
        Self::new()
    }
}

impl Game for ScenePreview {
    fn boot(&mut self, ctx: &mut Context<'_>) {
        self.apply_camera(ctx);
    }

    fn update(&mut self, ctx: &mut Context<'_>) {
        let fb = ctx.fb_size;
        let scroll = ctx.input.scroll_y();
        if scroll != 0.0 && self.view_mode == ViewMode::Scene {
            let factor = if scroll > 0.0 { 0.9_f32 } else { 1.1_f32 };
            self.cam_height = (self.cam_height * factor).clamp(40.0, 2000.0);
        }
        let pan = ctx.input.middle_down() || ctx.input.secondary_down();
        if pan && self.view_mode == ViewMode::Scene {
            let cur = ctx.input.cursor_px();
            if self.cam_drag {
                let aspect = if fb[1] > 0.0 { fb[0] / fb[1] } else { 1.0 };
                let height = self.cam_height;
                let width = height * aspect;
                let dx = -(cur[0] - self.cam_drag_px[0]) / fb[0].max(1.0) * width;
                let dy = (cur[1] - self.cam_drag_px[1]) / fb[1].max(1.0) * height;
                self.cam_pos.x += dx;
                self.cam_pos.y += dy;
            }
            self.cam_drag = true;
            self.cam_drag_px = cur;
        } else {
            self.cam_drag = false;
        }

        // Scene view always uses the editor camera. Game+Play leaves the camera alone
        // so a plugin can own it; Game+Edit still uses the editor camera.
        if self.view_mode == ViewMode::Scene || !self.simulate {
            self.apply_camera(ctx);
        }

        if self.simulate {
            integrate_velocities(ctx.world, ctx.dt);
            if let Some(update) = self.plugin_update {
                let ptr = ctx as *mut Context<'_> as *mut ();
                self.plugin_ok = update(ptr);
            }
        }

        let draw_edit = self.gizmos && self.view_mode == ViewMode::Scene && !self.simulate;
        if !draw_edit {
            return;
        }

        if self.show_grid {
            draw_grid(ctx, self.cam_pos, self.cam_height);
        }

        let white = ctx.gfx.white_texture();
        let ids: Vec<_> = ctx.world.iter().map(|(id, _)| id).collect();
        for id in ids {
            let Some((pos, rot, scale)) = ctx.world.draw_pose(id) else {
                continue;
            };
            let Some(object) = ctx.world.get(id) else {
                continue;
            };
            let w = if object.size[0] > 0.0 {
                object.size[0] * scale[0]
            } else {
                32.0 * scale[0]
            }
            .abs()
            .max(8.0);
            let h = if object.size[1] > 0.0 {
                object.size[1] * scale[1]
            } else {
                32.0 * scale[1]
            }
            .abs()
            .max(8.0);

            if object.sprite.is_none() {
                let mut sprite = Sprite::new(white, pos, [w, h]);
                sprite.rotation = rot;
                sprite.color = [0.25, 0.75, 1.0, 0.55];
                ctx.scene.push(sprite);
            }

            if self.selected == Some(id) {
                let pad = 4.0;
                let mut ring = Sprite::new(white, pos, [w + pad * 2.0, h + pad * 2.0]);
                ring.rotation = rot;
                ring.color = [1.0, 0.85, 0.2, 0.35];
                ctx.scene.push(ring);
                draw_gizmo(ctx, white, self.gizmo_layout(pos), self.tool);
            }
        }
    }
}

fn draw_grid(ctx: &mut Context<'_>, cam: Vec3, height: f32) {
    let white = ctx.gfx.white_texture();
    let spacing = 16.0_f32;
    let aspect = if ctx.fb_size[1] > 0.0 {
        ctx.fb_size[0] / ctx.fb_size[1]
    } else {
        1.0
    };
    let half_h = height * 0.5;
    let half_w = half_h * aspect;
    let alpha = (1.0 - (height / 1200.0).clamp(0.0, 1.0) * 0.85).clamp(0.08, 0.45);
    let x0 = ((cam.x - half_w) / spacing).floor() * spacing;
    let x1 = ((cam.x + half_w) / spacing).ceil() * spacing;
    let y0 = ((cam.y - half_h) / spacing).floor() * spacing;
    let y1 = ((cam.y + half_h) / spacing).ceil() * spacing;
    let mut x = x0;
    while x <= x1 {
        let mut line = Sprite::new(white, Vec3::new(x, cam.y, 0.0), [1.0, half_h * 2.0]);
        line.color = [0.35, 0.4, 0.5, alpha];
        ctx.scene.push(line);
        x += spacing;
    }
    let mut y = y0;
    while y <= y1 {
        let mut line = Sprite::new(white, Vec3::new(cam.x, y, 0.0), [half_w * 2.0, 1.0]);
        line.color = [0.35, 0.4, 0.5, alpha];
        ctx.scene.push(line);
        y += spacing;
    }
}

fn draw_gizmo(ctx: &mut Context<'_>, white: beton::TextureId, layout: GizmoLayout, tool: ToolMode) {
    // Scene sprites sort by Z. Keep handles just inside the editor camera's near plane.
    let mut c = layout.center;
    c.z = ctx.camera.eye.z - 0.2;
    let len = layout.axis_len;
    let thick = (len * 0.08).max(2.0);
    match tool {
        ToolMode::Move | ToolMode::Scale => {
            // X axis (red)
            let mut x = Sprite::new(white, Vec3::new(c.x + len * 0.5, c.y, c.z), [len, thick]);
            x.color = [1.0, 0.25, 0.2, 0.95];
            ctx.scene.push(x);
            // Y axis (green)
            let mut y = Sprite::new(white, Vec3::new(c.x, c.y + len * 0.5, c.z), [thick, len]);
            y.color = [0.25, 1.0, 0.35, 0.95];
            ctx.scene.push(y);
            // Center
            let mut mid = Sprite::new(white, c, [thick * 2.2, thick * 2.2]);
            mid.color = if matches!(tool, ToolMode::Scale) {
                [0.95, 0.95, 0.2, 0.95]
            } else {
                [0.95, 0.95, 0.95, 0.95]
            };
            ctx.scene.push(mid);
            let _ = Handle::MoveX; // keep Handle imported for callers
        }
        ToolMode::Rotate => {
            // Approximate ring with axis-aligned box outline
            let segs = 16;
            for i in 0..segs {
                let a0 = (i as f32 / segs as f32) * std::f32::consts::TAU;
                let a1 = ((i + 1) as f32 / segs as f32) * std::f32::consts::TAU;
                let p0 = Vec3::new(c.x + a0.cos() * len, c.y + a0.sin() * len, 0.0);
                let p1 = Vec3::new(c.x + a1.cos() * len, c.y + a1.sin() * len, 0.0);
                let mid = Vec3::new((p0.x + p1.x) * 0.5, (p0.y + p1.y) * 0.5, c.z);
                let dx = p1.x - p0.x;
                let dy = p1.y - p0.y;
                let seg_len = (dx * dx + dy * dy).sqrt().max(1.0);
                let mut s = Sprite::new(white, mid, [seg_len, thick]);
                s.rotation = dy.atan2(dx);
                s.color = [0.4, 0.75, 1.0, 0.95];
                ctx.scene.push(s);
            }
        }
    }
}
