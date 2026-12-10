use std::collections::HashMap;
use crate::{base::objects::{self, Shapes}, comp::{drawable::Drawable, rigidbody::RigidBody}, shared_type::ObjectID};


pub struct World {
    objects: Vec<Shapes>,
    obj_id_map: HashMap<ObjectID, usize>,
    obj_id_map_index: ObjectID,
    gravity: f32,
}

impl World {
    pub fn new(objects: Option<Vec<Shapes>>) -> Self {
        let objects = objects.unwrap_or(Vec::default());
        let mut obj_id_map = HashMap::new();
        let mut obj_id_map_index = 0;
        for index in 0..objects.len() {
            obj_id_map.insert(obj_id_map_index, index);
            obj_id_map_index += 1;
        }

        Self {
            objects: objects,
            obj_id_map: obj_id_map,
            obj_id_map_index: obj_id_map_index,
            gravity: 10.0
        }
    }

    pub fn get_obj_mut(&mut self, obj_id: ObjectID) -> Option<&mut Shapes> {
        let index = *self.obj_id_map.get(&obj_id)?;
        self.objects.get_mut(index)
    }

    pub fn add_obj(&mut self, object: Shapes) -> ObjectID {
        let id = self.obj_id_map_index;
        self.obj_id_map.insert(id, self.objects.len());
        self.objects.push(object);
        self.obj_id_map_index += 1;
        id
    }

    pub fn step(&mut self, dt: f32) {
        for obj in &mut self.objects {
            obj.update(dt);
            obj.render();
        }
    }
}
