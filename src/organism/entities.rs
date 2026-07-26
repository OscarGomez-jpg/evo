use macroquad::prelude::Vec2;

pub struct Food {
    pub pos: Vec2,
    pub generation: u32,
    pub decay_duration: f32,
}

pub struct Poop {
    pub pos: Vec2,
    pub age: f32,
    pub generation: u32,
}

pub struct Corpse {
    pub pos: Vec2,
    pub age: f32,
    pub energy: f32,
}

pub fn nearest_food_to<'a>(foods: &'a [Food], pos: Vec2) -> Option<&'a Food> {
    foods.iter().min_by(|a, b| {
        a.pos
            .distance_squared(pos)
            .partial_cmp(&b.pos.distance_squared(pos))
            .unwrap()
    })
}
