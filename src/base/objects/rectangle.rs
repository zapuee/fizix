
use crate::{base::objects::Shapes, comp::{drawable::Drawable, rigidbody::{RigidBody, RigidBodyState}}, primitive::Vec2};

#[derive(Clone)]
pub struct Rectangle {
    rigid_body_state: RigidBodyState
}

// For now, the constructor directly wraps Rectangle in the Shapes enum
// to simplify object creation.
// Eventually, implement From<Rectangle> for Shapes and use Into<Shapes>
// to separate object construction from enum conversion.
// This would allow Rectangle to be constructed independently of Shapes.impl Rectangle {
impl Rectangle {
    pub fn new() -> Shapes {
        Shapes::Rectangle(Self {
            rigid_body_state: RigidBodyState {
                position: Vec2::default(),
                velocity: Vec2::default(),
                acceleration: Vec2::default()
            }
        })
    }
}

impl RigidBody for Rectangle {
    fn body_state(&mut self) -> &mut RigidBodyState {
        &mut self.rigid_body_state
    }
}

impl Drawable for Rectangle {
    fn render(&self) {
        println!("hallo");
    }
}



