//! Local fixed-step test driver. No transport or extra session fields.
use super::{Game, Input, Session};
use crate::Key;

/// One ordered physical input event for [`Session::step_fixed`].
/// A button or key value of true means down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FrameInput {
    /// Physical keyboard key and state.
    Key(Key, bool),
    /// Primary pointer button.
    Primary(bool),
    /// Secondary pointer button.
    Secondary(bool),
    /// Middle pointer button.
    Middle(bool),
    /// Cursor coordinates in framebuffer pixels.
    Cursor(f32, f32),
    /// Cursor left the surface.
    Leave,
    /// Vertical wheel delta.
    Scroll(f32),
}

fn validate(time: f32, dt: f32, events: &[FrameInput]) -> Result<f32, &'static str> {
    let next = time + dt;
    if !(dt > 0.0 && dt <= 0.1 && next > time && next.is_finite()) {
        return Err("expected an advancing step of at most 0.1 seconds");
    }
    if events.len() > 256 {
        return Err("too many events for one step");
    }
    let mut scroll = 0.0;
    for event in events {
        match *event {
            FrameInput::Cursor(x, y) if !x.is_finite() || !y.is_finite() => {
                return Err("non-finite cursor position");
            }
            FrameInput::Scroll(dy) => {
                scroll += dy;
                if !scroll.is_finite() {
                    return Err("non-finite scroll");
                }
            }
            _ => {}
        }
    }
    Ok(next)
}

fn feed(input: &mut Input, events: &[FrameInput]) {
    input.begin_frame();
    for event in events {
        match *event {
            FrameInput::Key(key, down) => input.key_event(key, down),
            FrameInput::Primary(down) => input.pointer_event(down),
            FrameInput::Secondary(down) => input.secondary_event(down),
            FrameInput::Middle(down) => input.middle_event(down),
            FrameInput::Cursor(x, y) => input.cursor_moved(x, y),
            FrameInput::Leave => input.cursor_left(),
            FrameInput::Scroll(dy) => input.scroll(dy),
        }
    }
}

impl Session {
    /// Boot once, then advance by dt seconds without drawing or reading a wall-clock delta.
    /// Use a fresh session and a constant dt for replay. Mixing real-time steps, external
    /// input, networking or other external state can make a replay nondeterministic.
    /// Each step clears previous edges and scroll, retains held buttons and keys, and
    /// applies events in order. Presentation is optional. Rejects invalid time steps,
    /// non-finite pointer data and batches over 256 events before mutating the session.
    pub fn step_fixed<G: Game>(
        &mut self,
        game: &mut G,
        dt: f32,
        events: &[FrameInput],
    ) -> Result<(), &'static str> {
        let next = validate(self.time, dt, events)?;
        self.boot(game);
        feed(&mut self.input, events);
        self.time = next;
        self.frame_elapsed = dt;
        self.update_frame(game, dt);
        // The next update hit-tests the previous layout, even without a present.
        let white = self.gfx.white_texture();
        self.ui
            .layout(self.fb_size, white, |id| self.gfx.texture_size(id));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use FrameInput::*;

    #[test]
    fn rejects_invalid_frames_before_feed() {
        for dt in [0.0, -0.1, 0.101, f32::INFINITY, f32::NAN] {
            assert!(validate(0.0, dt, &[]).is_err());
        }
        assert!(validate(f32::MAX, 0.1, &[]).is_err());
        assert!(validate(0.0, 0.1, &[Leave; 256]).is_ok());
        assert!(validate(0.0, 0.1, &[Leave; 257]).is_err());
        assert!(validate(0.0, 0.1, &[Cursor(0.0, f32::NAN)]).is_err());
        assert!(validate(0.0, 0.1, &[Scroll(f32::MAX); 2]).is_err());
    }

    #[test]
    fn ordered_edges_survive_one_update_without_present() {
        let mut input = Input::default();
        let k = crate::Key::KeyA;
        feed(
            &mut input,
            &[
                Key(k, true),
                Primary(true),
                Secondary(true),
                Middle(true),
                Cursor(12.0, 24.0),
                Scroll(3.0),
                Scroll(-1.0),
            ],
        );
        assert!(input.pressed(k) && input.pointer_pressed() && input.cursor_inside());
        assert_eq!(input.cursor_px(), [12.0, 24.0]);
        assert_eq!(input.scroll_y(), 2.0);
        feed(&mut input, &[Key(k, true), Leave]);
        assert!(
            input.down(k) && input.pointer_down() && input.middle_down() && input.secondary_down()
        );
        assert!(!input.pressed(k) && !input.pointer_pressed() && !input.cursor_inside());
        assert_eq!(input.scroll_y(), 0.0);
        feed(
            &mut input,
            &[
                Key(k, false),
                Primary(false),
                Middle(false),
                Secondary(false),
            ],
        );
        assert!(input.released(k) && input.pointer_released());
        assert!(!input.middle_down() && !input.secondary_down());
        feed(&mut input, &[Key(k, true), Key(k, false)]);
        assert!(input.pressed(k) && input.released(k) && !input.down(k));
        assert!(!input.pointer_released());
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    #[ignore = "requires an offscreen GPU adapter"]
    fn fixed_session_replays_identically() {
        use crate::Context;
        #[derive(Default)]
        struct Recorder {
            boots: u32,
            frames: Vec<(f32, f32, bool, bool, bool)>,
        }
        impl Game for Recorder {
            fn boot(&mut self, ctx: &mut Context) {
                assert_eq!((ctx.time, ctx.dt), (0.0, 0.0));
                self.boots += 1;
            }
            fn update(&mut self, ctx: &mut Context) {
                let k = crate::Key::KeyA;
                let id = crate::UiId(1);
                assert_eq!(ctx.ui.clicked(id), self.frames.len() == 1);
                ctx.ui
                    .node(id, crate::style!(width: 20 pt, height: 20 pt), |_| {});
                self.frames.push((
                    ctx.time,
                    ctx.dt,
                    ctx.input.pressed(k),
                    ctx.input.down(k),
                    ctx.input.released(k),
                ));
            }
        }
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let adapter = pollster::block_on(instance.request_adapter(&Default::default())).unwrap();
        let (device, queue) =
            pollster::block_on(adapter.request_device(&Default::default())).unwrap();
        let replay = || {
            let mut session = Session::with_device(
                device.clone(),
                queue.clone(),
                wgpu::TextureFormat::Rgba8Unorm,
                32,
                32,
            )
            .unwrap();
            let mut game = Recorder::default();
            let k = crate::Key::KeyA;
            let dt = 0.0625;
            assert!(session
                .step_fixed(&mut game, dt, &[Key(k, true), Scroll(f32::NAN)])
                .is_err());
            assert!(!session.booted() && !session.input().down(k));
            session.step_fixed(&mut game, dt, &[Key(k, true)]).unwrap();
            session
                .step_fixed(&mut game, dt, &[Cursor(5.0, 5.0), Primary(true)])
                .unwrap();
            session.step_fixed(&mut game, dt, &[Key(k, false)]).unwrap();
            assert_eq!(game.boots, 1);
            assert_eq!(session.time(), 3.0 * dt);
            assert_eq!(
                game.frames,
                vec![
                    (dt, dt, true, true, false),
                    (2.0 * dt, dt, false, true, false),
                    (3.0 * dt, dt, false, false, true)
                ]
            );
            game.frames
        };
        assert_eq!(replay(), replay());
    }
}
