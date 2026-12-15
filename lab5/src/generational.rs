use std::collections::{HashMap, HashSet};
use std::fmt;
use std::num::NonZeroUsize;

use crate::{InvalidObject, ObjectId};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Generation {
    Young,
    Old,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GenerationalError {
    OutOfMemory(Generation),
    InvalidObject(ObjectId),
    InvalidEdge { object: ObjectId, index: usize },
}

impl From<InvalidObject> for GenerationalError {
    fn from(error: InvalidObject) -> Self {
        Self::InvalidObject(error.0)
    }
}

impl fmt::Display for GenerationalError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OutOfMemory(Generation::Young) => write!(formatter, "nursery is out of memory"),
            Self::OutOfMemory(Generation::Old) => {
                write!(formatter, "old generation is out of memory")
            }
            Self::InvalidObject(id) => InvalidObject(*id).fmt(formatter),
            Self::InvalidEdge { object, index } => {
                write!(formatter, "object {object:?} has no edge at index {index}")
            }
        }
    }
}

impl std::error::Error for GenerationalError {}

#[derive(Clone)]
struct YoungObject {
    id: ObjectId,
    age: usize,
    children: Vec<Option<ObjectId>>,
}

struct Nursery {
    objects: Vec<YoungObject>,
    offsets: HashMap<ObjectId, usize>,
}

impl Nursery {
    fn new(capacity: usize) -> Self {
        Self {
            objects: Vec::with_capacity(capacity),
            offsets: HashMap::with_capacity(capacity),
        }
    }

    fn push(&mut self, object: YoungObject) {
        self.offsets.insert(object.id, self.objects.len());
        self.objects.push(object);
    }

    fn clear(&mut self) {
        self.objects.clear();
        self.offsets.clear();
    }

    fn copy_from(&mut self, from: &Self, id: ObjectId) {
        if !self.offsets.contains_key(&id)
            && let Some(&offset) = from.offsets.get(&id)
        {
            let mut object = from.objects[offset].clone();
            object.age += 1;
            self.push(object);
        }
    }
}

pub struct Context {
    nursery: Nursery,
    to_space: Nursery,
    old: HashMap<ObjectId, Vec<Option<ObjectId>>>,
    roots: HashSet<ObjectId>,
    remembered: HashSet<ObjectId>,
    nursery_capacity: usize,
    old_capacity: usize,
    promotion_age: usize,
}

impl Context {
    pub fn new(nursery_capacity: usize, old_capacity: usize, promotion_age: NonZeroUsize) -> Self {
        Self {
            nursery: Nursery::new(nursery_capacity),
            to_space: Nursery::new(nursery_capacity),
            old: HashMap::new(),
            roots: HashSet::new(),
            remembered: HashSet::new(),
            nursery_capacity,
            old_capacity,
            promotion_age: promotion_age.get(),
        }
    }

    pub fn alloc(&mut self, child_count: usize) -> Result<ObjectId, GenerationalError> {
        if self.nursery.objects.len() == self.nursery_capacity {
            self.collect_minor()?;
            if self.nursery.objects.len() == self.nursery_capacity {
                return Err(GenerationalError::OutOfMemory(Generation::Young));
            }
        }

        let id = ObjectId::fresh();
        self.nursery.push(YoungObject {
            id,
            age: 0,
            children: vec![None; child_count],
        });
        Ok(id)
    }

    pub fn add_root(&mut self, id: ObjectId) -> Result<(), InvalidObject> {
        self.children(id)?;
        self.roots.insert(id);
        Ok(())
    }

    pub fn remove_root(&mut self, id: ObjectId) -> bool {
        self.roots.remove(&id)
    }

    pub fn set_edge(
        &mut self,
        object: ObjectId,
        index: usize,
        child: Option<ObjectId>,
    ) -> Result<(), GenerationalError> {
        if index >= self.children(object)?.len() {
            return Err(GenerationalError::InvalidEdge { object, index });
        }
        if let Some(child) = child {
            self.children(child)?;
        }

        if let Some(&offset) = self.nursery.offsets.get(&object) {
            self.nursery.objects[offset].children[index] = child;
        } else {
            let children = self.old.get_mut(&object).expect("validated old object");
            children[index] = child;
            if children
                .iter()
                .flatten()
                .any(|id| self.nursery.offsets.contains_key(id))
            {
                self.remembered.insert(object);
            } else {
                self.remembered.remove(&object);
            }
        }
        Ok(())
    }

    pub fn children(&self, id: ObjectId) -> Result<&[Option<ObjectId>], InvalidObject> {
        if let Some(&offset) = self.nursery.offsets.get(&id) {
            return Ok(&self.nursery.objects[offset].children);
        }
        self.old
            .get(&id)
            .map(Vec::as_slice)
            .ok_or(InvalidObject(id))
    }

    pub fn generation(&self, id: ObjectId) -> Result<Generation, InvalidObject> {
        if self.nursery.offsets.contains_key(&id) {
            return Ok(Generation::Young);
        }
        if self.old.contains_key(&id) {
            return Ok(Generation::Old);
        }
        Err(InvalidObject(id))
    }

    pub fn objects(&self) -> impl Iterator<Item = ObjectId> + '_ {
        self.nursery
            .objects
            .iter()
            .map(|object| object.id)
            .chain(self.old.keys().copied())
    }

    pub fn remembered_objects(&self) -> impl Iterator<Item = ObjectId> + '_ {
        self.remembered.iter().copied()
    }

    pub fn collect_minor(&mut self) -> Result<(), GenerationalError> {
        let promotions = self.evacuate_young();
        if promotions > self.old_capacity - self.old.len() {
            self.collect_major();
            let promotions = self.evacuate_young();
            if promotions > self.old_capacity - self.old.len() {
                self.to_space.clear();
                return Err(GenerationalError::OutOfMemory(Generation::Old));
            }
        }

        std::mem::swap(&mut self.nursery, &mut self.to_space);
        self.to_space.clear();
        let Nursery { objects, offsets } = &mut self.nursery;
        offsets.clear();
        objects.retain_mut(|object| {
            if object.age == self.promotion_age {
                self.old
                    .insert(object.id, std::mem::take(&mut object.children));
                self.remembered.insert(object.id);
                false
            } else {
                offsets.insert(object.id, offsets.len());
                true
            }
        });
        self.remembered.retain(|id| {
            self.old[id]
                .iter()
                .flatten()
                .any(|child| offsets.contains_key(child))
        });
        Ok(())
    }

    fn evacuate_young(&mut self) -> usize {
        self.to_space.clear();
        for &root in &self.roots {
            self.to_space.copy_from(&self.nursery, root);
        }
        for id in &self.remembered {
            for &child in self.old[id].iter().flatten() {
                self.to_space.copy_from(&self.nursery, child);
            }
        }

        let mut scan = 0;
        let mut promotions = 0;
        while scan < self.to_space.objects.len() {
            let object = &self.to_space.objects[scan];
            promotions += usize::from(object.age == self.promotion_age);
            for index in 0..object.children.len() {
                if let Some(child) = self.to_space.objects[scan].children[index] {
                    self.to_space.copy_from(&self.nursery, child);
                }
            }
            scan += 1;
        }
        promotions
    }

    pub fn collect_major(&mut self) {
        let mut marked = HashSet::new();
        let mut pending: Vec<_> = self.roots.iter().copied().collect();
        while let Some(id) = pending.pop() {
            if marked.insert(id) {
                let children = self.children(id).expect("valid root or child handle");
                pending.extend(children.iter().flatten().copied());
            }
        }

        self.old.retain(|id, _| marked.contains(id));
        self.remembered.retain(|id| self.old.contains_key(id));
        for object in &mut self.nursery.objects {
            for edge in &mut object.children {
                if let Some(id) = edge
                    && !self.nursery.offsets.contains_key(id)
                    && !self.old.contains_key(id)
                {
                    *edge = None;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allocation_pressure_promotes_survivors_and_preserves_cross_generation_edges() {
        let mut gc = Context::new(4, 2, NonZeroUsize::new(2).unwrap());
        let anchor = gc.alloc(2).unwrap();
        let discarded = gc.alloc(0).unwrap();
        gc.add_root(anchor).unwrap();
        gc.add_root(discarded).unwrap();

        let first_short_lived: Vec<_> = (0..5).map(|_| gc.alloc(0).unwrap()).collect();
        assert_eq!(gc.generation(anchor), Ok(Generation::Old));
        assert_eq!(gc.generation(discarded), Ok(Generation::Old));
        for &id in &first_short_lived[..4] {
            assert_eq!(gc.generation(id), Err(InvalidObject(id)));
        }
        assert!(gc.remove_root(discarded));

        let carrier = gc.alloc(2).unwrap();
        gc.set_edge(anchor, 0, Some(carrier)).unwrap();
        gc.set_edge(carrier, 0, Some(anchor)).unwrap();
        assert_eq!(gc.remembered_objects().collect::<Vec<_>>(), [anchor]);

        let more_short_lived: Vec<_> = (0..3).map(|_| gc.alloc(0).unwrap()).collect();
        assert_eq!(gc.generation(carrier), Ok(Generation::Young));
        assert_eq!(gc.generation(discarded), Ok(Generation::Old));
        assert_eq!(
            gc.generation(more_short_lived[0]),
            Err(InvalidObject(more_short_lived[0]))
        );

        let late = gc.alloc(1).unwrap();
        gc.set_edge(carrier, 1, Some(late)).unwrap();
        gc.set_edge(late, 0, Some(carrier)).unwrap();
        gc.alloc(0).unwrap();
        gc.alloc(0).unwrap();
        assert_eq!(gc.generation(carrier), Ok(Generation::Old));
        assert_eq!(gc.generation(late), Ok(Generation::Young));
        assert_eq!(gc.generation(discarded), Err(InvalidObject(discarded)));
        assert_eq!(gc.children(anchor), Ok([Some(carrier), None].as_slice()));
        assert_eq!(
            gc.children(carrier),
            Ok([Some(anchor), Some(late)].as_slice())
        );
        assert_eq!(gc.children(late), Ok([Some(carrier)].as_slice()));
        assert_eq!(gc.remembered_objects().collect::<Vec<_>>(), [carrier]);

        gc.set_edge(anchor, 1, Some(late)).unwrap();
        gc.set_edge(anchor, 0, Some(late)).unwrap();
        gc.set_edge(anchor, 0, Some(carrier)).unwrap();
        assert_eq!(
            gc.remembered_objects().collect::<HashSet<_>>(),
            HashSet::from([anchor, carrier])
        );
        gc.set_edge(anchor, 1, None).unwrap();
        gc.set_edge(carrier, 1, Some(anchor)).unwrap();
        assert_eq!(gc.remembered_objects().count(), 0);

        for _ in 0..64 {
            gc.alloc(0).unwrap();
        }
        gc.collect_minor().unwrap();
        assert_eq!(gc.generation(late), Err(InvalidObject(late)));
        assert_eq!(
            gc.objects().collect::<HashSet<_>>(),
            HashSet::from([anchor, carrier])
        );
        for object in gc.objects() {
            for &child in gc.children(object).unwrap().iter().flatten() {
                assert!(gc.generation(child).is_ok());
            }
        }
    }

    #[test]
    fn major_traces_through_young_roots_and_leaves_the_nursery_in_place() {
        let mut gc = Context::new(4, 2, NonZeroUsize::MIN);
        let live_old = gc.alloc(1).unwrap();
        let dead_old = gc.alloc(1).unwrap();
        gc.add_root(live_old).unwrap();
        gc.add_root(dead_old).unwrap();
        gc.collect_minor().unwrap();
        gc.remove_root(live_old);
        gc.remove_root(dead_old);

        let young_root = gc.alloc(1).unwrap();
        let unreachable_young = gc.alloc(1).unwrap();
        let young_child = gc.alloc(0).unwrap();
        gc.add_root(young_root).unwrap();
        gc.set_edge(young_root, 0, Some(live_old)).unwrap();
        gc.set_edge(live_old, 0, Some(young_child)).unwrap();
        gc.set_edge(unreachable_young, 0, Some(dead_old)).unwrap();
        gc.set_edge(dead_old, 0, Some(unreachable_young)).unwrap();
        let nursery_start = gc.nursery.objects.as_ptr();

        gc.collect_major();

        assert_eq!(gc.nursery.objects.as_ptr(), nursery_start);
        assert!(gc.nursery.objects.iter().all(|object| object.age == 0));
        assert_eq!(
            gc.objects().collect::<HashSet<_>>(),
            HashSet::from([young_root, unreachable_young, young_child, live_old])
        );
        assert_eq!(gc.children(young_root), Ok([Some(live_old)].as_slice()));
        assert_eq!(gc.children(live_old), Ok([Some(young_child)].as_slice()));
        assert_eq!(gc.children(unreachable_young), Ok([None].as_slice()));
        assert_eq!(gc.remembered_objects().collect::<Vec<_>>(), [live_old]);
    }

    #[test]
    fn promotion_reports_old_generation_oom_when_major_cannot_make_room() {
        let mut gc = Context::new(1, 1, NonZeroUsize::MIN);
        let old = gc.alloc(0).unwrap();
        gc.add_root(old).unwrap();
        let young = gc.alloc(0).unwrap();
        gc.add_root(young).unwrap();
        assert_eq!(gc.generation(old), Ok(Generation::Old));

        assert_eq!(
            gc.alloc(0),
            Err(GenerationalError::OutOfMemory(Generation::Old))
        );
        assert_eq!(gc.generation(young), Ok(Generation::Young));

        gc.remove_root(old);
        assert!(gc.alloc(0).is_ok());
        assert_eq!(gc.generation(young), Ok(Generation::Old));
        assert_eq!(gc.generation(old), Err(InvalidObject(old)));
    }
}
