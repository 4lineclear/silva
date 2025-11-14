//! the arena's implementation
//!
//! # Implementation
//!
//! Based on [boxcar], [slotmap-boxcar], and [sharded-slab]
//!
//! [boxcar]: https://github.com/ibraheemdev/boxcar
//! [slotmap-boxcar]: https://github.com/SabrinaJewson/boxcar.rs
//! [sharded-slab]: https://github.com/hawkw/sharded-slab
//!
//!

use crate::{
    Index, Node,
    atom::{AtomSpec, Local, Shared},
};

pub mod bucket;
pub mod raw;
pub mod slot;

// export just for Index
pub use raw::MAX_INDEX;

/// An alias for a non thread safe [`Arena`]
pub type LocalArena<T> = Arena<T, Local>;
/// An alias for a thread safe [`Arena`]
pub type SharedArena<T> = Arena<T, Shared>;

/// The arena where [`Node`]s are stored
pub struct Arena<T, AS: AtomSpec> {
    raw: raw::Arena<T, AS>,
}

impl<T, AS: AtomSpec> Default for Arena<T, AS> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T, AS: AtomSpec> std::ops::Index<Index> for Arena<T, AS> {
    type Output = Node<T, AS>;

    #[inline]
    fn index(&self, index: Index) -> &Self::Output {
        self.get(index).expect("index is uninitialized")
    }
}

impl<T, AS: AtomSpec> Arena<T, AS> {
    /// Construct a new, empty, tree.
    pub const fn new() -> Self {
        Self {
            raw: raw::Arena::new(),
        }
    }

    /// Create a tree with atleast the given capacity
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            raw: raw::Arena::with_capacity(capacity),
        }
    }

    /// Reserve atleast `additional` more slots
    pub fn reserve(&self, additional: usize) {
        self.raw.reserve(additional);
    }

    /// Get the node of the given [`Index`]
    ///
    /// This returns an option since `index` may have come from another [`Arena`]
    pub fn get(&self, index: Index) -> Option<&Node<T, AS>> {
        self.raw.get(index)
    }

    /// Add a new node
    pub fn push(&self, parent: Option<Index>, value: T) -> &Node<T, AS> {
        self.raw.push_with(parent, |_| value)
    }

    /// Add a new node using the given function
    pub fn push_with(&self, parent: Option<Index>, f: impl FnOnce(Index) -> T) -> &Node<T, AS> {
        self.raw.push_with(parent, f)
    }

    /// returns `true` if the given node belongs to this arena
    pub fn contains(&self, node: &Node<T, AS>) -> bool {
        self.raw.contains(node)
    }

    /// Get the number of available nodes
    pub fn count(&self) -> usize {
        self.raw.count()
    }

    /// Get the number of available slots
    ///
    /// `capacity` + `SLOTS`([`usize::BITS`]) should always be a power of two.
    pub fn capacity(&self) -> usize {
        self.raw.capacity()
    }
}
