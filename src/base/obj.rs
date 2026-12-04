
use crate::comp::rigidbody::{RigidBody, RigidBodyState};


pub struct Obj {
    rigid_body_state: &mut RigidBodyState
}

impl RigidBody for Obj {
    fn body_state(&mut self) -> &mut RigidBodyState {
        self.rigid_body_state
    }
}
