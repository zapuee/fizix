mod primitive;
mod comp;
mod base;
mod shared_type;

use macroquad::{color::BLACK, window::{clear_background, next_frame}};
use crate::base::{objects::circle, world::World};


#[macroquad::main("fizix demo")]
async fn main() {
    let mut wrld = World::new(None);
    let obj = circle::Circle::new();
    wrld.add_obj(obj);

    loop {
        clear_background(BLACK);

        wrld.step();

        next_frame().await;
    }
}
