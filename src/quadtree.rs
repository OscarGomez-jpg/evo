use macroquad::prelude::{Rect, Vec2, vec2};

use crate::constants::{QT_CAPACITY, QT_MAX_DEPTH};

// ponytail: flat-array quadtree rebuilt every frame, O(n log n) insert + O(log n)
// near-query. Swap for spatial hashing if populations exceed ~5k.
#[derive(Clone, Copy)]
pub struct QtItem {
    pub pos: Vec2,
    pub id: usize,
}

pub struct Qtree {
    bounds: Rect,
    items: Vec<QtItem>,
    children: Option<Box<[Qtree; 4]>>,
}

impl Qtree {
    pub fn new(bounds: Rect) -> Self {
        Self {
            bounds,
            items: Vec::with_capacity(QT_CAPACITY),
            children: None,
        }
    }

    fn contains(bounds: &Rect, p: Vec2) -> bool {
        p.x >= bounds.x
            && p.x <= bounds.x + bounds.w
            && p.y >= bounds.y
            && p.y <= bounds.y + bounds.h
    }

    fn subdivide(&mut self) {
        let r = self.bounds;
        let hw = r.w / 2.0;
        let hh = r.h / 2.0;
        let kids = [
            Qtree::new(Rect::new(r.x, r.y, hw, hh)),
            Qtree::new(Rect::new(r.x + hw, r.y, hw, hh)),
            Qtree::new(Rect::new(r.x, r.y + hh, hw, hh)),
            Qtree::new(Rect::new(r.x + hw, r.y + hh, hw, hh)),
        ];
        let existing = std::mem::take(&mut self.items);
        self.children = Some(Box::new(kids));
        for it in existing {
            self.insert_child(it, 0);
        }
    }

    fn insert_child(&mut self, item: QtItem, depth: u32) {
        let any_match = if let Some(kids) = self.children.as_mut() {
            let mut hit = None;
            for k in kids.iter_mut() {
                if Self::contains(&k.bounds, item.pos) {
                    hit = Some(k);
                    break;
                }
            }
            match hit {
                Some(k) => {
                    k.insert(item, depth + 1);
                    true
                }
                None => false,
            }
        } else {
            false
        };
        if !any_match {
            self.items.push(item);
        }
    }

    pub fn insert(&mut self, item: QtItem, depth: u32) {
        if !Self::contains(&self.bounds, item.pos) {
            return;
        }
        if self.children.is_some() {
            self.insert_child(item, depth);
            return;
        }
        if self.items.len() < QT_CAPACITY || depth >= QT_MAX_DEPTH {
            self.items.push(item);
            return;
        }
        self.subdivide();
        self.insert_child(item, depth);
    }

    pub fn query(&self, point: Vec2, radius: f32, out: &mut Vec<usize>) {
        // prune: does this node's bounds intersect the query disc?
        let cx = point.x.clamp(self.bounds.x, self.bounds.x + self.bounds.w);
        let cy = point.y.clamp(self.bounds.y, self.bounds.y + self.bounds.h);
        if point.distance_squared(vec2(cx, cy)) > radius * radius {
            return;
        }
        let r2 = radius * radius;
        for it in &self.items {
            if it.pos.distance_squared(point) <= r2 {
                out.push(it.id);
            }
        }
        if let Some(kids) = &self.children {
            for k in kids.iter() {
                k.query(point, radius, out);
            }
        }
    }
}
