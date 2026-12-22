//! Host-driven game loop: step a [`Game`] and draw into a window or offscreen target.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;

use crate::core::audio::Audio;
use crate::core::camera::{Camera, Projection};
use crate::core::input::Input;
use crate::core::math::Vec3;
use crate::core::net::Net;
use crate::core::object::World;
use crate::core::particles::Particles;
use crate::core::platform::Instant;
use crate::core::render::{FrameError, Gfx, Renderer};
use crate::core::scene::Scene;
use crate::core::ui::Ui;

use super::{Context, Game};

#[cfg(feature = "inspection")]
mod inspection;

/// Owns GPU state and per-frame handles so a host (window loop or editor) can step a game.
pub struct Session {
    renderer: Renderer,
    gfx: Gfx,
    used_textures: HashSet<crate::TextureId>,
    frame_elapsed: f32,
    audio: Audio,
    input: Input,
    net: Net,
    world: World,
    particles: Particles,
    scene: Scene,
    ui: Ui,
    camera: Camera,
    continuous: bool,
    booted: bool,
    start: Instant,
    last: Instant,
    time: f32,
    fb_size: [f32; 2],
}

#[cfg(feature = "automation")]
mod automation;
#[cfg(feature = "automation")]
pub use automation::FrameInput;

impl Session {
    /// Create on an existing GPU device for offscreen / embedded drawing.
    pub fn with_device(
        device: wgpu::Device,
        queue: wgpu::Queue,
        format: wgpu::TextureFormat,
        width: u32,
        height: u32,
    ) -> Result<Self, String> {
        let (renderer, gfx) = Renderer::from_device(device, queue, format, width, height)?;
        Ok(Self::from_parts(
            renderer,
            gfx,
            [width.max(1) as f32, height.max(1) as f32],
        ))
    }

    fn from_parts(renderer: Renderer, gfx: Gfx, fb_size: [f32; 2]) -> Self {
        let now = Instant::now();
        Self {
            renderer,
            gfx,
            used_textures: HashSet::new(),
            frame_elapsed: 0.0,
            audio: Audio::silent(),
            input: Input::default(),
            net: Net::new(),
            world: World::new(),
            particles: Particles::new(),
            scene: Scene::default(),
            ui: Ui::default(),
            camera: Camera::default(),
            continuous: true,
            booted: false,
            start: now,
            last: now,
            time: 0.0,
            fb_size,
        }
    }

    /// Install preloaded asset bytes and open audio when the platform allows it at boot.
    pub fn install_assets(
        &mut self,
        files: HashMap<PathBuf, Vec<u8>>,
        open_audio: bool,
    ) {
        let files = Arc::new(files);
        self.gfx.install_files(Arc::clone(&files));
        if open_audio {
            self.audio = Audio::new();
        }
        self.audio.install_files(files);
    }

    /// Mutable input for feeding host events.
    pub fn input_mut(&mut self) -> &mut Input {
        &mut self.input
    }

    /// Current input snapshot.
    pub fn input(&self) -> &Input {
        &self.input
    }

    /// Active camera.
    pub fn camera_mut(&mut self) -> &mut Camera {
        &mut self.camera
    }

    /// Active camera.
    pub fn camera(&self) -> &Camera {
        &self.camera
    }

    /// Retained game-object hierarchy.
    pub fn world(&self) -> &World {
        &self.world
    }

    /// Retained game-object hierarchy.
    pub fn world_mut(&mut self) -> &mut World {
        &mut self.world
    }

    /// Texture / shader store.
    pub fn gfx(&self) -> &Gfx {
        &self.gfx
    }

    /// Texture / shader store.
    pub fn gfx_mut(&mut self) -> &mut Gfx {
        &mut self.gfx
    }

    /// Framebuffer size in physical pixels.
    pub fn fb_size(&self) -> [f32; 2] {
        self.fb_size
    }

    /// Whether the game asked for continuous redraws.
    pub fn continuous(&self) -> bool {
        self.continuous
    }

    /// Whether [`Game::boot`] has run.
    pub fn booted(&self) -> bool {
        self.booted
    }

    /// Seconds since boot.
    pub fn time(&self) -> f32 {
        self.time
    }

    /// Renderer used for present / offscreen targets.
    pub fn renderer_mut(&mut self) -> &mut Renderer {
        &mut self.renderer
    }

    /// Resize the draw target and report the new framebuffer size to the game.
    pub fn resize(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }
        self.renderer.resize(width, height);
        self.fb_size = [width as f32, height as f32];
    }

    /// Open audio after a user gesture when the platform requires one.
    pub fn try_open_audio(&mut self) {
        if !self.audio.has_device() {
            self.audio.try_open_device();
        }
    }

    /// Run [`Game::boot`] once assets and GPU are ready.
    pub fn boot<G: Game>(&mut self, game: &mut G) {
        if self.booted {
            return;
        }
        self.with_context(0.0, |ctx| game.boot(ctx));
        self.booted = true;
        let now = Instant::now();
        self.start = now;
        self.last = now;
        self.time = 0.0;
    }

    /// Borrow a [`Context`] for host-driven game helpers (editor Play / edit).
    pub fn with_context<R>(&mut self, dt: f32, f: impl FnOnce(&mut Context<'_>) -> R) -> R {
        self.net.begin_frame();
        self.ui.begin_frame(
            self.input.cursor_px(),
            self.input.cursor_inside(),
            self.input.pointer_pressed(),
        );
        let result = {
            let mut ctx = Context {
                dt,
                time: self.time,
                input: &self.input,
                net: &mut self.net,
                fb_size: self.fb_size,
                gfx: &mut self.gfx,
                audio: &mut self.audio,
                world: &mut self.world,
                particles: &mut self.particles,
                scene: &mut self.scene,
                ui: &mut self.ui,
                camera: &mut self.camera,
                continuous: &mut self.continuous,
            };
            f(&mut ctx)
        };
        self.net.end_frame();
        result
    }

    /// Advance one frame: update the game and collect sprites. Does not present.
    pub fn step<G: Game>(&mut self, game: &mut G, dt: Option<f32>) {
        if !self.booted {
            self.boot(game);
        }

        let now = Instant::now();
        self.frame_elapsed = (now - self.last).as_secs_f32().min(0.1);
        let dt = dt.unwrap_or(self.frame_elapsed);
        self.last = now;
        self.time = (now - self.start).as_secs_f32();
        self.update_frame(game, dt);
    }

    fn update_frame<G: Game>(&mut self, game: &mut G, dt: f32) {
        self.scene.clear();
        self.net.begin_frame();
        self.ui.begin_frame(
            self.input.cursor_px(),
            self.input.cursor_inside(),
            self.input.pointer_pressed(),
        );

        {
            let mut ctx = Context {
                dt,
                time: self.time,
                input: &self.input,
                net: &mut self.net,
                fb_size: self.fb_size,
                gfx: &mut self.gfx,
                audio: &mut self.audio,
                world: &mut self.world,
                particles: &mut self.particles,
                scene: &mut self.scene,
                ui: &mut self.ui,
                camera: &mut self.camera,
                continuous: &mut self.continuous,
            };
            game.update(&mut ctx);
        }
        self.net.end_frame();
        self.audio.reap_finished();
        self.audio.resolve(dt);

        for (id, object) in self.world.iter() {
            let Some(sprite) = object.sprite.clone() else {
                continue;
            };
            let Some((pos, rot, scale)) = self.world.draw_pose(id) else {
                continue;
            };
            let mut drawn = sprite;
            drawn.center = pos;
            drawn.rotation += rot;
            drawn.size = [drawn.size[0] * scale[0], drawn.size[1] * scale[1]];
            self.scene.push(drawn);
        }
        self.particles.push_to_scene(&mut self.scene);
    }

    /// Present the current scene to the window surface.
    pub fn present(&mut self) -> Result<(), FrameError> {
        let (sprites, ui_sprites, view_proj, ui_view_proj) = self.prepare_draw();
        let result = self
            .renderer
            .render(view_proj, &sprites, ui_view_proj, &ui_sprites, &self.gfx);
        self.gfx.reap(&self.used_textures, self.frame_elapsed);
        self.input.begin_frame();
        result
    }

    /// Draw the current scene into an offscreen color texture.
    pub fn present_to_texture(&mut self, texture: &wgpu::Texture) {
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let (sprites, ui_sprites, view_proj, ui_view_proj) = self.prepare_draw();
        self.renderer.render_into(
            &view,
            view_proj,
            &sprites,
            ui_view_proj,
            &ui_sprites,
            &self.gfx,
        );
        self.gfx.reap(&self.used_textures, self.frame_elapsed);
        self.input.begin_frame();
    }

    fn prepare_draw(
        &mut self,
    ) -> (
        Vec<crate::core::scene::Sprite>,
        Vec<crate::core::scene::Sprite>,
        crate::core::math::Mat4,
        crate::core::math::Mat4,
    ) {
        let sprites = self.scene.take_sorted();
        let white = self.gfx.white_texture();
        self.ui
            .layout(self.fb_size, white, |id| self.gfx.texture_size(id));
        let ui_sprites = self.ui.take_sprites();

        let aspect = self.renderer.aspect();
        let view_proj = self.camera.view_proj(aspect);
        let ui_camera = Camera {
            eye: Vec3::new(0.0, 0.0, 10.0),
            target: Vec3::ZERO,
            up: Vec3::Y,
            projection: Projection::Orthographic {
                height: self.fb_size[1].max(1.0),
                near: 0.1,
                far: 100.0,
            },
        };
        let ui_view_proj =
            ui_camera.view_proj(self.fb_size[0].max(1.0) / self.fb_size[1].max(1.0));

        self.used_textures.clear();
        self.used_textures.insert(white);
        self.used_textures.extend(sprites.iter().chain(&ui_sprites).map(|s| s.texture));
        self.gfx.ensure_resident(&self.used_textures);

        (sprites, ui_sprites, view_proj, ui_view_proj)
    }
}
