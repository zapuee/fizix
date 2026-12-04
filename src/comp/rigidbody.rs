use crate::primitive::Vec2;

pub struct RigidBodyState {
    position: Vec2,
    velocity: Vec2,
    acceleration: Vec2,
}

pub trait RigidBody {
    fn body_state(&mut self) -> &mut RigidBodyState;

    fn update(&mut self, dt: f32) {
        let state = self.body_state();
        state.position = state.position + state.velocity;
        state.velocity = state.velocity + state.acceleration;
    } 

    fn render(&self);
}

