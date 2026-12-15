use std::collections::{HashMap, HashSet};

use crate::{InvalidObject, ObjectId};

#[derive(Default)]
struct Object {
    marked: bool,
    children: Vec<ObjectId>,
}

#[derive(Default)]
pub struct Context {
    heap: HashMap<ObjectId, Object>,
    roots: HashSet<ObjectId>,
}

impl Context {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn alloc(&mut self) -> ObjectId {
        let id = ObjectId::fresh();
        self.heap.insert(id, Object::default());
        id
    }

    pub fn add_root(&mut self, id: ObjectId) -> Result<(), InvalidObject> {
        if !self.heap.contains_key(&id) {
            return Err(InvalidObject(id));
        }
        self.roots.insert(id);
        Ok(())
    }

    pub fn remove_root(&mut self, id: ObjectId) -> bool {
        self.roots.remove(&id)
    }

    pub fn add_edge(&mut self, parent: ObjectId, child: ObjectId) -> Result<(), InvalidObject> {
        if !self.heap.contains_key(&child) {
            return Err(InvalidObject(child));
        }
        let object = self.heap.get_mut(&parent).ok_or(InvalidObject(parent))?;
        object.children.push(child);
        Ok(())
    }

    pub fn children(&self, id: ObjectId) -> Option<&[ObjectId]> {
        self.heap.get(&id).map(|object| object.children.as_slice())
    }

    pub fn objects(&self) -> impl Iterator<Item = ObjectId> + '_ {
        self.heap.keys().copied()
    }

    pub fn collect(&mut self) {
        self.mark();
        self.sweep();
    }

    fn mark(&mut self) {
        let mut pending: Vec<_> = self.roots.iter().copied().collect();
        while let Some(id) = pending.pop() {
            let object = self.heap.get_mut(&id).expect("valid root or child handle");
            if !object.marked {
                object.marked = true;
                pending.extend(object.children.iter().copied());
            }
        }
    }

    fn sweep(&mut self) {
        self.heap
            .retain(|_, object| std::mem::take(&mut object.marked));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collect_keeps_exactly_the_reachable_objects_and_their_edges() {
        let mut gc = Context::new();
        let root = gc.alloc();
        let second_root = gc.alloc();
        let first = gc.alloc();
        let second = gc.alloc();
        let dead_first = gc.alloc();
        let dead_second = gc.alloc();
        let isolated = gc.alloc();

        gc.add_root(root).unwrap();
        gc.add_root(second_root).unwrap();
        let live_edges = [
            (root, first),
            (second_root, second),
            (first, second),
            (second, first),
        ];
        for (parent, child) in live_edges {
            gc.add_edge(parent, child).unwrap();
        }
        gc.add_edge(dead_first, dead_second).unwrap();
        gc.add_edge(dead_second, dead_first).unwrap();
        gc.add_edge(dead_second, first).unwrap();

        gc.collect();

        let alive: HashSet<_> = gc.objects().collect();
        assert_eq!(alive, HashSet::from([root, second_root, first, second]));
        let mut surviving_edges = HashSet::new();
        for parent in alive {
            for &child in gc.children(parent).unwrap() {
                assert!(gc.children(child).is_some(), "dangling edge to {child:?}");
                surviving_edges.insert((parent, child));
            }
        }
        assert_eq!(surviving_edges, HashSet::from(live_edges));
        for id in [dead_first, dead_second, isolated] {
            assert!(gc.children(id).is_none());
        }
    }

    #[test]
    fn collect_reclaims_a_cycle_after_its_root_is_removed() {
        let mut gc = Context::new();
        let root = gc.alloc();
        let child = gc.alloc();
        gc.add_root(root).unwrap();
        gc.add_edge(root, child).unwrap();
        gc.add_edge(child, root).unwrap();

        gc.collect();
        assert_eq!(gc.objects().count(), 2);

        assert!(gc.remove_root(root));
        gc.collect();
        assert_eq!(gc.objects().count(), 0);
    }

    #[test]
    fn rejects_collected_and_foreign_handles() {
        let mut gc = Context::new();
        let collected = gc.alloc();
        gc.collect();
        let live = gc.alloc();
        let mut other_gc = Context::new();
        let foreign = other_gc.alloc();

        for id in [collected, foreign] {
            assert_eq!(gc.add_root(id), Err(InvalidObject(id)));
            assert_eq!(gc.add_edge(live, id), Err(InvalidObject(id)));
            assert_eq!(gc.add_edge(id, live), Err(InvalidObject(id)));
        }
        assert_eq!(gc.children(live), Some([].as_slice()));
    }
}
