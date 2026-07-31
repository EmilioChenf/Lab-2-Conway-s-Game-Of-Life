use std::time::{Duration, Instant};

use minifb::{Key, KeyRepeat, ScaleMode, Window, WindowOptions};

mod framebuffer;
mod game_of_life;
mod patterns;

use framebuffer::Framebuffer;
use game_of_life::GameOfLife;

const LOGICAL_WIDTH: usize = 100;
const LOGICAL_HEIGHT: usize = 100;
const WINDOW_WIDTH: usize = 800;
const WINDOW_HEIGHT: usize = 800;
const DEAD_COLOR: u32 = 0x170B2C;
const LIVE_COLOR: u32 = 0xFFE66D;
const DEFAULT_INTERVAL: f64 = 0.12;
const MIN_INTERVAL: f64 = 0.03;
const MAX_INTERVAL: f64 = 1.0;

fn main() {
    let mut window = Window::new(
        "Conway's Game of Life",
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
        WindowOptions {
            resize: true,
            scale_mode: ScaleMode::AspectRatioStretch,
            ..WindowOptions::default()
        },
    )
    .expect("no se pudo crear la ventana");
    window.set_target_fps(60);

    let mut framebuffer = Framebuffer::new(LOGICAL_WIDTH, LOGICAL_HEIGHT);
    framebuffer.set_background_color(DEAD_COLOR);
    let mut game = GameOfLife::new(LOGICAL_WIDTH, LOGICAL_HEIGHT);
    game.load_initial_pattern();

    let mut paused = false;
    let mut interval = DEFAULT_INTERVAL;
    let mut accumulator = 0.0;
    let mut previous = Instant::now();

    while window.is_open() && !window.is_key_down(Key::Escape) {
        let now = Instant::now();
        accumulator += now.duration_since(previous).as_secs_f64();
        previous = now;

        if window.is_key_pressed(Key::Space, KeyRepeat::No) {
            paused = !paused;
            accumulator = 0.0;
        }
        if window.is_key_pressed(Key::R, KeyRepeat::No) {
            game.reset();
            accumulator = 0.0;
        }
        if window.is_key_pressed(Key::C, KeyRepeat::No) {
            game.clear();
            paused = true;
            accumulator = 0.0;
        }
        if paused && window.is_key_pressed(Key::N, KeyRepeat::No) {
            game.step();
        }
        if window.is_key_pressed(Key::Up, KeyRepeat::No)
            || window.is_key_pressed(Key::Equal, KeyRepeat::No)
        {
            interval = (interval * 0.8).max(MIN_INTERVAL);
        }
        if window.is_key_pressed(Key::Down, KeyRepeat::No)
            || window.is_key_pressed(Key::Minus, KeyRepeat::No)
        {
            interval = (interval * 1.25).min(MAX_INTERVAL);
        }

        if !paused {
            while accumulator >= interval {
                game.step();
                accumulator -= interval;
            }
        }

        game.render_to_framebuffer(&mut framebuffer, LIVE_COLOR);
        debug_assert!(framebuffer.get_color(0, 0).is_some());
        window
            .update_with_buffer(&framebuffer.buffer, LOGICAL_WIDTH, LOGICAL_HEIGHT)
            .expect("no se pudo presentar el framebuffer");
        window.set_title(&format!(
            "Conway | Generación {} | {} vivas | {} | {:.0} ms",
            game.generation(),
            game.live_count(),
            if paused { "PAUSA" } else { "EJECUTANDO" },
            interval * 1000.0
        ));

        // `set_target_fps` normally throttles; this prevents a busy loop on unusual backends.
        std::thread::sleep(Duration::from_millis(1));
    }
}
