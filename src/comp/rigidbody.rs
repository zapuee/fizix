use crate::{primitive::Vec2, shared_type::Coordinate};

#[derive(Clone)]
pub struct RigidBodyState {
    pub position: Vec2,
    pub velocity: Vec2,
    pub acceleration: Vec2,
}

pub trait RigidBody {
    fn body_state(&mut self) -> &mut RigidBodyState;

    fn update(&mut self, dt: f32) {
        let state = self.body_state();
        state.velocity = state.velocity + state.acceleration * dt;
        state.position = state.position + state.velocity * dt;
    } 
}

