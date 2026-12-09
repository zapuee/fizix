mod primitive;
mod comp;
mod base;
mod shared_type;

use macroquad::{color::BLACK, time::get_frame_time, window::{clear_background, next_frame}};
use crate::{base::{objects::{Shapes, circle}, world::World}, comp::rigidbody::RigidBody};


#[macroquad::main("fizix demo")]
async fn main() {
    let mut wrld = World::new(None);
    let mut obj = circle::Circle::new();
    let mut state = obj.body_state();
    state.acceleration.y = 0.05;
    state.position.x = 10.0;
    wrld.add_obj(obj);

    loop {
        let dt = get_frame_time();
        clear_background(BLACK);

        wrld.step(&dt);

        next_frame().await;
    }
}
