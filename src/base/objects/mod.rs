use crate::comp::{drawable::{self, Drawable}, rigidbody::{RigidBody, RigidBodyState}};

pub mod rectangle;
pub mod circle;

pub enum Shapes {
    Circle(circle::Circle),
    Rectangle(rectangle::Rectangle)
}

impl RigidBody for Shapes {
    fn body_state(&mut self) -> &mut RigidBodyState {
        match self {
            Self::Circle(circle) => circle.body_state(),
            Self::Rectangle(rectangle) => rectangle.body_state()
        }
    }

    fn update(&mut self, dt: &f32) {
        match self {
            Self::Circle(circle) => circle.update(dt),
            Self::Rectangle(rectangle) => rectangle.update(dt),
        };
    }
}

impl Drawable for Shapes {
    fn render(&self) {
        match self {
            Self::Circle(circle) => circle.render(),
            Self::Rectangle(rectangle) => rectangle.render()
        };
    }
}


