
use macroquad::{color::{self, Color}, shapes::draw_circle};

use crate::{
    base::objects::Shapes,
    comp::{drawable::Drawable, rigidbody::{RigidBody, RigidBodyState}},
    primitive::{Vec2}
};

#[derive(Clone)]
pub struct Circle {
    rigid_body_state: RigidBodyState,
    radius: f32,
    color: Color
}

// For now, the constructor directly wraps Circle in the Shapes enum
// to simplify object creation.
// Eventually, implement From<Circle> for Shapes and use Into<Shapes>
// to separate object construction from enum conversion.
// This would allow Circle to be constructed independently of Shapes.impl Circle {
impl Circle {
    pub fn new() -> Shapes {
        Shapes::Circle(Self {
            rigid_body_state: RigidBodyState {
                position: Vec2::default(),
                velocity: Vec2::default(),
                acceleration: Vec2::default()
            },
            radius: 10.0,
            color: Color {
                r: 255.0,
                g: 255.0,
                b: 255.0,
                a: 1.0
            }
        })
    }
}

impl RigidBody for Circle {
    fn body_state(&mut self) -> &mut RigidBodyState {
        &mut self.rigid_body_state
    }
}

impl Drawable for Circle {
    fn render(&self) {
        draw_circle(
            self.rigid_body_state.position.x,
            self.rigid_body_state.position.y,
            self.radius,
            self.color
        );
        println!("{}", self.rigid_body_state.position.x);
        println!("{}", self.rigid_body_state.position.y);
    }
}
