use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct ObjectId(u64);

impl ObjectId {
    pub(crate) fn fresh() -> Self {
        static NEXT_ID: AtomicU64 = AtomicU64::new(0);

        let id = NEXT_ID
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |id| id.checked_add(1))
            .expect("object ID space exhausted");
        Self(id)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct InvalidObject(pub ObjectId);

impl fmt::Display for InvalidObject {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "object {:?} is absent from this heap", self.0)
    }
}

impl std::error::Error for InvalidObject {}
