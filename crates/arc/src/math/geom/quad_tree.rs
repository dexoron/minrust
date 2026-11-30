//! Mirrors `arc.math.geom.QuadTree`.
//!
//! Generic bound placement: Java has `<T extends QuadTreeObject>` on the class;
//! Rust needs the bound on the impl blocks instead so `QuadTree<T>` can be
//! stored in structs with looser bounds.

use super::{Rect, Vec2};

/// Floor for node size; stacked objects would otherwise split forever.
const MIN_NODE_SIZE: f32 = 10.0;
/// Maximum objects in a leaf before splitting.
const MAX_OBJECTS_PER_NODE: usize = 5;

/// Represents an object in a [`QuadTree`].
pub trait QuadTreeObject {
    /// Fills `out` with this element's rough bounding box. It should never be
    /// smaller than the actual object, but may be larger.
    fn hitbox(&self, out: &mut Rect);
}

/// A basic quad tree.
#[derive(Clone, Debug)]
pub struct QuadTree<T> {
    pub bounds: Rect,
    pub objects: Vec<T>,
    pub bot_left: Option<Box<QuadTree<T>>>,
    pub bot_right: Option<Box<QuadTree<T>>>,
    pub top_left: Option<Box<QuadTree<T>>>,
    pub top_right: Option<Box<QuadTree<T>>>,
    pub leaf: bool,
    pub total_objects: usize,
}

impl<T> QuadTree<T> {
    pub fn new(bounds: Rect) -> Self {
        QuadTree {
            bounds,
            objects: Vec::new(),
            bot_left: None,
            bot_right: None,
            top_left: None,
            top_right: None,
            leaf: true,
            total_objects: 0,
        }
    }

    /// Removes all objects.
    pub fn clear(&mut self) {
        self.objects.clear();
        self.total_objects = 0;
        if !self.leaf {
            if let Some(c) = &mut self.top_left {
                c.clear();
            }
            if let Some(c) = &mut self.top_right {
                c.clear();
            }
            if let Some(c) = &mut self.bot_left {
                c.clear();
            }
            if let Some(c) = &mut self.bot_right {
                c.clear();
            }
        }
        self.leaf = true;
    }

    /// Resizes the tree, dropping all children (Java `EntityGroup.resize`).
    pub fn resize(&mut self, x: f32, y: f32, w: f32, h: f32) {
        *self = QuadTree::new(Rect::new(x, y, w, h));
    }
}

impl<T: QuadTreeObject> QuadTree<T> {
    fn split(&mut self) {
        if !self.leaf || self.bounds.width <= MIN_NODE_SIZE || self.bounds.height <= MIN_NODE_SIZE {
            return;
        }

        let sub_w = self.bounds.width / 2.0;
        let sub_h = self.bounds.height / 2.0;

        if self.bot_left.is_none() {
            let b = self.bounds;
            self.bot_left = Some(Box::new(QuadTree::new(Rect::new(b.x, b.y, sub_w, sub_h))));
            self.bot_right = Some(Box::new(QuadTree::new(Rect::new(b.x + sub_w, b.y, sub_w, sub_h))));
            self.top_left = Some(Box::new(QuadTree::new(Rect::new(b.x, b.y + sub_h, sub_w, sub_h))));
            self.top_right =
                Some(Box::new(QuadTree::new(Rect::new(b.x + sub_w, b.y + sub_h, sub_w, sub_h))));
        }
        self.leaf = false;

        // Transfer objects to children if they fit entirely in one.
        let mut i = 0;
        while i < self.objects.len() {
            let mut tmp = Rect::default();
            self.objects[i].hitbox(&mut tmp);
            match self.fitting_child_index(&tmp) {
                Some(child) => {
                    let obj = self.objects.swap_remove(i);
                    self.child_mut(child).as_mut().unwrap().insert(obj);
                }
                None => i += 1,
            }
        }
    }

    fn unsplit(&mut self) {
        if self.leaf {
            return;
        }
        let mut moved = Vec::new();
        for child in [
            Child::BotLeft,
            Child::BotRight,
            Child::TopLeft,
            Child::TopRight,
        ] {
            if let Some(c) = self.child_mut(child).as_mut() {
                moved.append(&mut c.objects);
                c.clear();
            }
        }
        self.objects.extend(moved);
        self.leaf = true;
    }

    fn child_mut(&mut self, child: Child) -> &mut Option<Box<QuadTree<T>>> {
        match child {
            Child::BotLeft => &mut self.bot_left,
            Child::BotRight => &mut self.bot_right,
            Child::TopLeft => &mut self.top_left,
            Child::TopRight => &mut self.top_right,
        }
    }

    fn child_ref(&self, child: Child) -> Option<&QuadTree<T>> {
        match child {
            Child::BotLeft => self.bot_left.as_deref(),
            Child::BotRight => self.bot_right.as_deref(),
            Child::TopLeft => self.top_left.as_deref(),
            Child::TopRight => self.top_right.as_deref(),
        }
    }

    /// Inserts an object into this node or its children, splitting as needed.
    pub fn insert(&mut self, obj: T) {
        let mut tmp = Rect::default();
        obj.hitbox(&mut tmp);
        if !self.bounds.overlaps(&tmp) {
            // New object not in quad tree, ignoring.
            return;
        }

        self.total_objects += 1;

        if self.leaf && self.objects.len() + 1 > MAX_OBJECTS_PER_NODE {
            self.split();
        }

        if self.leaf {
            self.objects.push(obj);
        } else {
            match self.fitting_child_index(&tmp) {
                Some(child) => self.child_mut(child).as_mut().unwrap().insert(obj),
                None => self.objects.push(obj),
            }
        }
    }

    /// Rebuilds this tree from scratch using the given objects.
    pub fn fill(&mut self, list: &[T])
    where
        T: Clone,
    {
        self.clear();
        self.total_objects = list.len();

        if list.len() <= MAX_OBJECTS_PER_NODE
            || self.bounds.width <= MIN_NODE_SIZE
            || self.bounds.height <= MIN_NODE_SIZE
        {
            self.objects.extend_from_slice(list);
            return;
        }

        let sub_w = self.bounds.width / 2.0;
        let sub_h = self.bounds.height / 2.0;
        if self.bot_left.is_none() {
            let b = self.bounds;
            self.bot_left = Some(Box::new(QuadTree::new(Rect::new(b.x, b.y, sub_w, sub_h))));
            self.bot_right = Some(Box::new(QuadTree::new(Rect::new(b.x + sub_w, b.y, sub_w, sub_h))));
            self.top_left = Some(Box::new(QuadTree::new(Rect::new(b.x, b.y + sub_h, sub_w, sub_h))));
            self.top_right =
                Some(Box::new(QuadTree::new(Rect::new(b.x + sub_w, b.y + sub_h, sub_w, sub_h))));
        }
        self.leaf = false;

        let mut fill_bl = Vec::new();
        let mut fill_br = Vec::new();
        let mut fill_tl = Vec::new();
        let mut fill_tr = Vec::new();

        for obj in list {
            let mut tmp = Rect::default();
            obj.hitbox(&mut tmp);
            match self.fitting_child_index(&tmp) {
                Some(Child::BotLeft) => fill_bl.push(obj.clone()),
                Some(Child::BotRight) => fill_br.push(obj.clone()),
                Some(Child::TopLeft) => fill_tl.push(obj.clone()),
                Some(Child::TopRight) => fill_tr.push(obj.clone()),
                None => self.objects.push(obj.clone()),
            }
        }

        self.bot_left.as_mut().unwrap().fill(&fill_bl);
        self.bot_right.as_mut().unwrap().fill(&fill_br);
        self.top_left.as_mut().unwrap().fill(&fill_tl);
        self.top_right.as_mut().unwrap().fill(&fill_tr);
    }

    /// Removes an object from this node or its children.
    pub fn remove(&mut self, obj: &T) -> bool
    where
        T: PartialEq,
    {
        let result;
        if self.leaf {
            result = match self.objects.iter().position(|o| o == obj) {
                Some(i) => {
                    self.objects.swap_remove(i);
                    true
                }
                None => false,
            };
        } else {
            let mut tmp = Rect::default();
            obj.hitbox(&mut tmp);
            result = match self.fitting_child_index(&tmp) {
                Some(child) => self.child_mut(child).as_mut().unwrap().remove(obj),
                None => match self.objects.iter().position(|o| o == obj) {
                    Some(i) => {
                        self.objects.swap_remove(i);
                        true
                    }
                    None => false,
                },
            };

            if self.total_objects <= MAX_OBJECTS_PER_NODE {
                self.unsplit();
            }
        }
        if result {
            self.total_objects -= 1;
        }
        result
    }

    /// Removes all objects matching `pred` from the whole tree.
    ///
    /// Java relies on `hitbox()` to descend to the right child; callers here
    /// (entity groups) only know an entity id, so every node is visited.
    pub fn remove_where(&mut self, pred: &mut impl FnMut(&T) -> bool) -> bool {
        let before = self.objects.len();
        self.objects.retain(|o| !pred(o));
        let mut removed = self.objects.len() != before;

        if !self.leaf {
            for child in Child::ALL {
                if let Some(c) = self.child_mut(child).as_mut() {
                    removed |= c.remove_where(pred);
                }
            }
        }

        if removed {
            self.total_objects = 0;
            self.recount();
            if self.total_objects <= MAX_OBJECTS_PER_NODE {
                self.unsplit();
            }
        }
        removed
    }

    fn recount(&mut self) -> usize {
        let mut total = self.objects.len();
        if !self.leaf {
            for child in Child::ALL {
                if let Some(c) = self.child_mut(child).as_mut() {
                    total += c.recount();
                }
            }
        }
        self.total_objects = total;
        total
    }

    fn fitting_child_index(&self, bounding_box: &Rect) -> Option<Child> {
        let vertical_midpoint = self.bounds.x + (self.bounds.width / 2.0);
        let horizontal_midpoint = self.bounds.y + (self.bounds.height / 2.0);

        let top_quadrant = bounding_box.y > horizontal_midpoint;
        let bottom_quadrant =
            bounding_box.y < horizontal_midpoint && (bounding_box.y + bounding_box.height) < horizontal_midpoint;

        if bounding_box.x < vertical_midpoint
            && bounding_box.x + bounding_box.width < vertical_midpoint
        {
            if top_quadrant {
                return Some(Child::TopLeft);
            } else if bottom_quadrant {
                return Some(Child::BotLeft);
            }
        } else if bounding_box.x > vertical_midpoint {
            if top_quadrant {
                return Some(Child::TopRight);
            } else if bottom_quadrant {
                return Some(Child::BotRight);
            }
        }

        None
    }

    /// Processes objects that may intersect the given rectangle (no false negatives).
    pub fn intersect_each(&self, x: f32, y: f32, width: f32, height: f32, out: &mut impl FnMut(&T)) {
        if !self.leaf {
            for child in Child::ALL {
                if let Some(c) = self.child_ref(child) {
                    if c.bounds.overlaps_xywh(x, y, width, height) {
                        c.intersect_each(x, y, width, height, out);
                    }
                }
            }
        }

        for item in &self.objects {
            let mut tmp = Rect::default();
            item.hitbox(&mut tmp);
            if tmp.overlaps_xywh(x, y, width, height) {
                out(item);
            }
        }
    }

    /// Fills `out` with objects that may intersect the given rectangle.
    pub fn intersect(&self, rect: &Rect, out: &mut Vec<T>)
    where
        T: Clone,
    {
        self.intersect_each(rect.x, rect.y, rect.width, rect.height, &mut |item| {
            out.push(item.clone())
        });
    }

    /// Adds all quad tree objects to `out`.
    pub fn get_objects(&self, out: &mut Vec<T>)
    where
        T: Clone,
    {
        out.extend_from_slice(&self.objects);
        if !self.leaf {
            for child in Child::ALL {
                if let Some(c) = self.child_ref(child) {
                    c.get_objects(out);
                }
            }
        }
    }

    /// Whether any object overlaps this rectangle (no false positives).
    pub fn any(&self, x: f32, y: f32, width: f32, height: f32) -> bool {
        if !self.leaf {
            for child in Child::ALL {
                if let Some(c) = self.child_ref(child) {
                    if c.bounds.overlaps_xywh(x, y, width, height) && c.any(x, y, width, height) {
                        return true;
                    }
                }
            }
        }
        self.objects.iter().any(|item| {
            let mut tmp = Rect::default();
            item.hitbox(&mut tmp);
            tmp.overlaps_xywh(x, y, width, height)
        })
    }

    /// Tries to find any object matching the predicate in this tree.
    pub fn find(
        &self,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        pred: &mut impl FnMut(&T) -> bool,
    ) -> Option<&T> {
        if !self.leaf {
            for child in Child::ALL {
                if let Some(c) = self.child_ref(child) {
                    if c.bounds.overlaps_xywh(x, y, width, height) {
                        if let Some(found) = c.find(x, y, width, height, pred) {
                            return Some(found);
                        }
                    }
                }
            }
        }
        self.objects.iter().find(|item| {
            let mut tmp = Rect::default();
            item.hitbox(&mut tmp);
            tmp.overlaps_xywh(x, y, width, height) && pred(item)
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Child {
    BotLeft,
    BotRight,
    TopLeft,
    TopRight,
}

impl Child {
    const ALL: [Child; 4] = [Child::TopLeft, Child::TopRight, Child::BotLeft, Child::BotRight];
}

/// Convenience: a quadtree entry that just caches a rectangle.
#[derive(Clone, Debug, PartialEq)]
pub struct RectObject {
    pub rect: Rect,
    pub id: i32,
}

impl QuadTreeObject for RectObject {
    fn hitbox(&self, out: &mut Rect) {
        *out = self.rect;
    }
}

/// Unused marker so `Vec2` stays referenced (matching Java's import set).
const _: fn() = || {
    let _ = Vec2::zero();
};

#[cfg(test)]
mod tests {
    use super::*;

    fn obj(x: f32, y: f32, id: i32) -> RectObject {
        RectObject { rect: Rect::new(x - 1.0, y - 1.0, 2.0, 2.0), id }
    }

    #[test]
    fn insert_splits_and_intersects() {
        let mut tree = QuadTree::new(Rect::new(0.0, 0.0, 400.0, 400.0));
        for i in 0..40 {
            let x = 20.0 + (i % 8) as f32 * 45.0;
            let y = 20.0 + (i / 8) as f32 * 45.0;
            tree.insert(obj(x, y, i));
        }
        assert!(!tree.leaf);
        assert_eq!(tree.total_objects, 40);

        let mut out = Vec::new();
        tree.intersect(&Rect::new(0.0, 0.0, 50.0, 50.0), &mut out);
        assert!(!out.is_empty());
        // Everything found is really in that rect.
        for o in &out {
            assert!(o.rect.overlaps_xywh(0.0, 0.0, 50.0, 50.0));
        }
        assert_eq!(out.len(), 1);

        assert!(tree.any(0.0, 0.0, 50.0, 50.0));
        assert!(!tree.any(300.0, 300.0, 30.0, 30.0));
    }

    #[test]
    fn fill_and_clear() {
        let mut tree = QuadTree::new(Rect::new(0.0, 0.0, 400.0, 400.0));
        let items: Vec<_> = (0..30)
            .map(|i| obj(20.0 + (i % 6) as f32 * 60.0, 20.0 + (i / 6) as f32 * 60.0, i))
            .collect();
        tree.fill(&items);
        assert_eq!(tree.total_objects, 30);

        let mut all = Vec::new();
        tree.get_objects(&mut all);
        assert_eq!(all.len(), 30);

        tree.clear();
        assert!(tree.leaf);
        assert_eq!(tree.total_objects, 0);
    }

    #[test]
    fn remove_unsplits() {
        let mut tree = QuadTree::new(Rect::new(0.0, 0.0, 400.0, 400.0));
        let items: Vec<_> = (0..30)
            .map(|i| obj(20.0 + (i % 6) as f32 * 60.0, 20.0 + (i / 6) as f32 * 60.0, i))
            .collect();
        for it in &items {
            tree.insert(it.clone());
        }
        for it in &items {
            assert!(tree.remove(it));
        }
        assert_eq!(tree.total_objects, 0);
        assert!(tree.objects.is_empty());
    }
}
