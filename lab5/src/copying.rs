use std::fmt;

use crate::ObjectId;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Address {
    offset: usize,
    id: ObjectId,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CopyingError {
    OutOfMemory,
    InvalidAddress(Address),
    InvalidEdge { object: Address, index: usize },
}

impl fmt::Display for CopyingError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OutOfMemory => write!(formatter, "semispace is out of memory"),
            Self::InvalidAddress(address) => write!(formatter, "invalid address {address:?}"),
            Self::InvalidEdge { object, index } => {
                write!(formatter, "object {object:?} has no edge at index {index}")
            }
        }
    }
}

impl std::error::Error for CopyingError {}

#[derive(Clone, Copy)]
struct Header {
    id: ObjectId,
    child_count: usize,
    forwarded_to: Option<Address>,
}

#[derive(Clone, Copy)]
enum Slot {
    Header(Header),
    Edge(Option<Address>),
}

pub struct Context {
    capacity: usize,
    from_space: Vec<Slot>,
    to_space: Vec<Slot>,
}

impl Context {
    pub fn new(capacity: usize) -> Self {
        Self {
            capacity,
            from_space: Vec::with_capacity(capacity),
            to_space: Vec::with_capacity(capacity),
        }
    }

    pub fn alloc(&mut self, child_count: usize) -> Result<Address, CopyingError> {
        let offset = self.from_space.len();
        if child_count >= self.capacity - offset {
            return Err(CopyingError::OutOfMemory);
        }

        let id = ObjectId::fresh();
        self.from_space.push(Slot::Header(Header {
            id,
            child_count,
            forwarded_to: None,
        }));
        self.from_space
            .resize(offset + 1 + child_count, Slot::Edge(None));
        Ok(Address { offset, id })
    }

    pub fn set_edge(
        &mut self,
        object: Address,
        index: usize,
        child: Option<Address>,
    ) -> Result<(), CopyingError> {
        let header = self.header(object)?;
        if index >= header.child_count {
            return Err(CopyingError::InvalidEdge { object, index });
        }
        if let Some(child) = child {
            self.header(child)?;
        }
        self.from_space[object.offset + 1 + index] = Slot::Edge(child);
        Ok(())
    }

    pub fn children(
        &self,
        object: Address,
    ) -> Result<impl ExactSizeIterator<Item = Option<Address>> + '_, CopyingError> {
        let count = self.header(object)?.child_count;
        let start = object.offset + 1;
        Ok(self.from_space[start..start + count].iter().map(|slot| {
            let Slot::Edge(child) = *slot else {
                unreachable!("expected an edge slot");
            };
            child
        }))
    }

    pub fn objects(&self) -> impl Iterator<Item = Address> + '_ {
        self.from_space
            .iter()
            .enumerate()
            .filter_map(|(offset, slot)| match slot {
                Slot::Header(header) => Some(Address {
                    offset,
                    id: header.id,
                }),
                Slot::Edge(_) => None,
            })
    }

    pub fn collect(&mut self, roots: &mut [Address]) -> Result<(), CopyingError> {
        for &root in roots.iter() {
            self.header(root)?;
        }

        if let Err(error) = self.evacuate(roots) {
            for slot in &mut self.from_space {
                if let Slot::Header(header) = slot {
                    header.forwarded_to = None;
                }
            }
            self.to_space.clear();
            return Err(error);
        }

        for root in roots {
            *root = self
                .header(*root)
                .expect("validated root")
                .forwarded_to
                .expect("evacuated root");
        }
        std::mem::swap(&mut self.from_space, &mut self.to_space);
        self.to_space.clear();
        Ok(())
    }

    fn header(&self, address: Address) -> Result<Header, CopyingError> {
        match self.from_space.get(address.offset) {
            Some(Slot::Header(header)) if header.id == address.id => Ok(*header),
            _ => Err(CopyingError::InvalidAddress(address)),
        }
    }

    fn copy(&mut self, address: Address) -> Result<Address, CopyingError> {
        let header = self.header(address)?;
        if let Some(forwarded_to) = header.forwarded_to {
            return Ok(forwarded_to);
        }

        let free = self.to_space.len();
        if header.child_count >= self.capacity - free {
            return Err(CopyingError::OutOfMemory);
        }

        let destination = Address {
            offset: free,
            id: ObjectId::fresh(),
        };
        self.to_space.push(Slot::Header(Header {
            id: destination.id,
            ..header
        }));
        let start = address.offset + 1;
        self.to_space
            .extend_from_slice(&self.from_space[start..start + header.child_count]);
        self.from_space[address.offset] = Slot::Header(Header {
            forwarded_to: Some(destination),
            ..header
        });
        Ok(destination)
    }

    fn evacuate(&mut self, roots: &[Address]) -> Result<(), CopyingError> {
        for &root in roots {
            self.copy(root)?;
        }

        let mut scan = 0;
        while scan < self.to_space.len() {
            let Slot::Header(header) = self.to_space[scan] else {
                unreachable!("scan must point to an object header");
            };
            let next = scan + 1 + header.child_count;
            for edge in scan + 1..next {
                if let Slot::Edge(Some(child)) = self.to_space[edge] {
                    self.to_space[edge] = Slot::Edge(Some(self.copy(child)?));
                }
            }
            scan = next;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collect_compacts_live_objects_and_rewrites_shared_and_cyclic_edges() {
        let mut gc = Context::new(14);
        let dead = gc.alloc(1).unwrap();
        let left = gc.alloc(1).unwrap();
        let right = gc.alloc(1).unwrap();
        let shared = gc.alloc(1).unwrap();
        let root = gc.alloc(3).unwrap();
        gc.set_edge(dead, 0, Some(dead)).unwrap();
        gc.set_edge(root, 0, Some(left)).unwrap();
        gc.set_edge(root, 1, Some(right)).unwrap();
        gc.set_edge(left, 0, Some(shared)).unwrap();
        gc.set_edge(right, 0, Some(shared)).unwrap();
        gc.set_edge(shared, 0, Some(root)).unwrap();

        let mut roots = [root, root];
        gc.collect(&mut roots).unwrap();

        let objects: Vec<_> = gc.objects().collect();
        let [new_root, new_left, new_right, new_shared] = objects.as_slice() else {
            panic!("expected four distinct live objects");
        };
        assert_eq!(roots, [*new_root, *new_root]);
        assert_eq!(new_root.offset, 0);
        assert_eq!(new_left.offset, 4);
        assert!(gc.children(root).is_err());
        assert!(gc.children(dead).is_err());
        assert!(
            gc.children(*new_root)
                .unwrap()
                .eq([Some(*new_left), Some(*new_right), None])
        );
        for &branch in &[*new_left, *new_right] {
            assert!(gc.children(branch).unwrap().eq([Some(*new_shared)]));
        }
        assert!(gc.children(*new_shared).unwrap().eq([Some(*new_root)]));

        gc.collect(&mut roots).unwrap();
        assert_eq!(gc.objects().count(), 4);
        assert_ne!(roots[0], *new_root);
        assert_eq!(roots[0], roots[1]);
    }

    #[test]
    fn exact_fit_can_be_collected_and_dead_slots_can_be_reused() {
        let mut gc = Context::new(3);
        let root = gc.alloc(1).unwrap();
        let child = gc.alloc(0).unwrap();
        gc.set_edge(root, 0, Some(child)).unwrap();
        assert_eq!(gc.alloc(0), Err(CopyingError::OutOfMemory));

        let mut roots = [root];
        gc.collect(&mut roots).unwrap();
        assert_eq!(gc.objects().count(), 2);
        assert_eq!(gc.alloc(0), Err(CopyingError::OutOfMemory));

        gc.collect(&mut []).unwrap();
        assert_eq!(gc.objects().count(), 0);
        assert!(gc.alloc(2).is_ok());
    }

    #[test]
    fn evacuation_oom_preserves_the_original_heap_and_roots() {
        let mut gc = Context::new(5);
        let root = gc.alloc(2).unwrap();
        let left = gc.alloc(0).unwrap();
        let right = gc.alloc(0).unwrap();
        gc.set_edge(root, 0, Some(left)).unwrap();
        gc.set_edge(root, 1, Some(right)).unwrap();

        let mut roots = [root];
        gc.capacity = 4;
        assert_eq!(gc.collect(&mut roots), Err(CopyingError::OutOfMemory));
        assert_eq!(roots, [root]);
        assert!(gc.objects().eq([root, left, right]));
        assert!(gc.children(root).unwrap().eq([Some(left), Some(right)]));

        gc.capacity = 5;
        gc.collect(&mut roots).unwrap();
        assert_eq!(gc.objects().count(), 3);
    }

    #[test]
    fn rejects_foreign_and_stale_addresses() {
        let mut gc = Context::new(2);
        let root = gc.alloc(1).unwrap();
        let mut other_gc = Context::new(1);
        let foreign = other_gc.alloc(0).unwrap();
        assert_eq!(
            gc.set_edge(root, 0, Some(foreign)),
            Err(CopyingError::InvalidAddress(foreign))
        );

        let mut roots = [root, foreign];
        assert_eq!(
            gc.collect(&mut roots),
            Err(CopyingError::InvalidAddress(foreign))
        );
        assert_eq!(roots, [root, foreign]);

        let mut roots = [root];
        gc.collect(&mut roots).unwrap();
        assert_eq!(
            gc.set_edge(roots[0], 0, Some(root)),
            Err(CopyingError::InvalidAddress(root))
        );
    }
}
