
use crate::{comp::{drawable::Drawable, rigidbody::{RigidBody, RigidBodyState}}, primitive::Vec2};

#[derive(Clone)]
pub struct Circle {
    rigid_body_state: RigidBodyState
}

impl Circle {
    pub fn new() -> Self {
        Self {
            rigid_body_state: RigidBodyState {
                position: Vec2::default(),
                velocity: Vec2::default(),
                acceleration: Vec2::default()
            }
        }
    }
}

impl RigidBody for Circle {
    fn body_state(&mut self) -> &mut RigidBodyState {
        &mut self.rigid_body_state
    }
}
