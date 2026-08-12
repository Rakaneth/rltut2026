use sola_raylib::prelude::*;

pub const CELL_SIZE: f32 = 32.;

pub struct Atlas {
    frames: Vec<Rectangle>,
    texture: Texture2D,
}

impl Atlas {
    pub fn new(
        filename: &str,
        cols: usize,
        rows: usize,
        rl: &mut RaylibHandle,
        thread: &RaylibThread,
    ) -> Self {
        let mut frames = vec![Rectangle::EMPTY; cols * rows];
        let texture = rl
            .load_texture(thread, filename)
            .expect("Texture not found");
        let tile_width: i32 = texture.width / cols as i32;
        let tile_height: i32 = texture.height / rows as i32;
        for i in 0..frames.len() {
            let x: i32 = (i % cols) as i32 * tile_width;
            let y: i32 = (i / cols) as i32 * tile_height;
            frames[i].x = x as f32;
            frames[i].y = y as f32;
            frames[i].width = tile_width as f32;
            frames[i].height = tile_height as f32;
        }
        Self { frames, texture }
    }

    pub fn draw_frame(
        &self,
        d: &mut RaylibDrawHandle,
        idx: usize,
        pos: Vector2,
        tint: impl Into<ffi::Color>,
    ) {
        let origin = Vector2 { x: 0., y: 0. };
        let dest = Rectangle {
            x: pos.x,
            y: pos.y,
            width: CELL_SIZE,
            height: CELL_SIZE,
        };
        d.draw_texture_pro(&self.texture, self.frames[idx], dest, origin, 0., tint);
    }
}
