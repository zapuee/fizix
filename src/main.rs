mod primitive;
mod comp;
mod shared_type;

use macroquad::{color::BLACK, window::{clear_background, next_frame}};
use crate::comp::world::{self, World};


#[macroquad::main("fizix demo")]
async fn main() {
    let test_world = World::new();

    loop {
        clear_background(BLACK);

        next_frame().await;
    }
}
