mod common;
pub mod copying;
pub mod generational;
pub mod mark_sweep;

pub use common::{InvalidObject, ObjectId};
pub use copying::{Address, Context as CopyingContext, CopyingError};
pub use generational::{Context as GenerationalContext, Generation, GenerationalError};
pub use mark_sweep::Context as MarkSweepContext;
