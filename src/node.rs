//! The nodes within an arena

use std::fmt;
use std::ptr::NonNull;
use std::sync::atomic::Ordering::AcqRel;
use std::sync::atomic::Ordering::Acquire;

use crate::atom::Atom;
use crate::atom::AtomPtr;
use crate::atom::AtomSpec;
use crate::{Arena, Index};

/// A node within an arena
pub struct Node<T, AS: AtomSpec> {
    /// This node's index, added for convenience
    index: Index,
    /// This nodes's parent
    parent: Option<NonNull<Self>>,
    /// This nodes's last added child
    child: AS::Ptr<Self>,
    /// The node after this one
    next: Option<NonNull<Self>>,
    /// The node's data
    pub value: T,
}

unsafe impl<T, AS> Send for Node<T, AS>
where
    AS: AtomSpec,
    AS::Ptr<Self>: Send,
    T: Send,
{
}
unsafe impl<T, AS> Sync for Node<T, AS>
where
    AS: AtomSpec,
    AS::Ptr<Self>: Sync,
    T: Sync,
{
}

impl<T: fmt::Debug, AS: AtomSpec> fmt::Debug for Node<T, AS> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Node")
            .field("index", &self.index)
            .field("parent", &self.parent().map(Self::index))
            .field("child", &self.child().map(Self::index))
            .field("next", &self.next().map(Self::index))
            .field("value", &self.value)
            .finish()
    }
}

impl<T, AS: AtomSpec> Node<T, AS> {
    /// create a new node
    ///
    /// # Safety
    ///
    /// The given `parent` should be located in the arena this node is to put in.
    pub(crate) const unsafe fn new(index: Index, parent: Option<&Self>, value: T) -> Self {
        Self {
            index,
            parent: match parent {
                Some(v) => Some(NonNull::from_ref(v)),
                None => None,
            },
            child: AS::Ptr::NULL,
            next: None,
            value,
        }
    }

    /// turns this node into a handle using the given arena
    ///
    /// # Panics
    ///
    /// panics if this `node` is not from the given `arena`
    pub fn handle(&self, arena: &AS::Rc<crate::Arena<T, AS>>) -> Handle<T, AS> {
        if arena.contains(self) {
            // SAFETY: node is confirmed to be in the arena
            unsafe { Handle::new(self, arena) }
        } else {
            panic!("this node does not belong to the given arena")
        }
    }

    /// A convenient wrapper for debugging a node
    pub const fn debug(&self) -> DebugNode<'_, T, AS> {
        DebugNode(self)
    }

    /// Get this node's index
    pub const fn index(&self) -> Index {
        self.index
    }

    /// Get this node's parent
    ///
    /// If [`None`] this node is a root
    pub fn parent(&self) -> Option<&Self> {
        // SAFETY: Node.parent is always sound
        Some(unsafe { self.parent?.as_ref() })
    }

    /// Get this node's latest child
    ///
    /// If [`None`] this node is a leaf
    pub fn child(&self) -> Option<&Self> {
        // SAFETY: Node.child is always sound
        unsafe { self.child.load(Acquire).as_ref() }
    }

    /// Get this node's next sibling
    pub fn next(&self) -> Option<&Self> {
        // SAFETY: Node.next is always sound
        Some(unsafe { self.next?.as_ref() })
    }

    /// Add a child to this node
    ///
    /// # Safety
    ///
    /// The given `node` must belong to the same arena as this one. The ptr to
    /// the `node` must be valid.
    pub(crate) unsafe fn set_child(&self, child: *mut Self) {
        // https://en.wikipedia.org/wiki/Non-blocking_linked_list
        let mut prev = self.child.load(Acquire);
        loop {
            // SAFETY: upheld by caller
            unsafe { (*child).next = NonNull::new(prev) };

            match self
                .child
                .compare_exchange_weak(prev, child, AcqRel, Acquire)
            {
                Err(next_prev) => prev = next_prev,
                Ok(_) => break,
            }
        }
    }

    /// Iterate over the ancestors of this node
    ///
    /// Iterator starts from this node's parent
    pub fn ancestors(&self) -> Ancestors<'_, T, AS> {
        Ancestors {
            curr: self.parent(),
        }
    }

    /// Iterate over the children of this node
    pub fn children(&self) -> Next<'_, T, AS> {
        Next { curr: self.child() }
    }

    /// Iterate over the next(previously added) nodes
    ///
    /// Skips this node
    pub fn iter_next(&self) -> Next<'_, T, AS> {
        Next { curr: self.next() }
    }
}

/// Iterates over nodes using [`Node::next`]
pub struct Next<'a, T, AS: AtomSpec> {
    curr: Option<&'a Node<T, AS>>,
}

impl<T: fmt::Debug, AS: AtomSpec> fmt::Debug for Next<'_, T, AS> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Next").field("curr", &self.curr).finish()
    }
}

impl<T, AS: AtomSpec> Clone for Next<'_, T, AS> {
    fn clone(&self) -> Self {
        Self { curr: self.curr }
    }
}

impl<'a, T, AS: AtomSpec> Iterator for Next<'a, T, AS> {
    type Item = &'a Node<T, AS>;

    fn next(&mut self) -> Option<Self::Item> {
        let node = self.curr.take()?;
        self.curr = node.next();
        Some(node)
    }
}

/// Iterates over nodes using [`Node::parent`]
pub struct Ancestors<'a, T, AS: AtomSpec> {
    curr: Option<&'a Node<T, AS>>,
}

impl<T: fmt::Debug, AS: AtomSpec> fmt::Debug for Ancestors<'_, T, AS> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Ancestors")
            .field("curr", &self.curr)
            .finish()
    }
}

impl<T, AS: AtomSpec> Clone for Ancestors<'_, T, AS> {
    fn clone(&self) -> Self {
        Self { curr: self.curr }
    }
}

impl<'a, T, AS: AtomSpec> Iterator for Ancestors<'a, T, AS> {
    type Item = &'a Node<T, AS>;

    fn next(&mut self) -> Option<Self::Item> {
        let node = self.curr.take()?;
        self.curr = node.parent();
        Some(node)
    }
}

/// A non-owning handle to a node
///
/// Uses an shared pointer to an [`Arena`] to safely forego a lifetime
pub struct Handle<T, AS: AtomSpec> {
    node: NonNull<Node<T, AS>>,
    arena: AS::Rc<Arena<T, AS>>,
}

impl<T: fmt::Debug, AS: AtomSpec> fmt::Debug for Handle<T, AS> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.node().fmt(f)
    }
}

// SAFETY: mirrors Arc
#[expect(clippy::non_send_fields_in_send_ty)]
unsafe impl<T, AS> Send for Handle<T, AS>
where
    AS: AtomSpec,
    AS::Rc<Self>: Send + Sync,
    T: Send + Sync,
{
}
unsafe impl<T, AS> Sync for Handle<T, AS>
where
    AS: AtomSpec,
    AS::Rc<Self>: Send + Sync,
    T: Send + Sync,
{
}

impl<T, AS: AtomSpec> Clone for Handle<T, AS> {
    fn clone(&self) -> Self {
        Self {
            node: self.node,
            arena: self.arena.clone(),
        }
    }
}

impl<T, AS: AtomSpec> Handle<T, AS> {
    /// create a new handle
    ///
    /// # Safety
    ///
    /// The given node should be obtained from the given [`Arena`]
    pub(crate) unsafe fn new(node: &Node<T, AS>, arena: &AS::Rc<Arena<T, AS>>) -> Self {
        debug_assert!(
            arena.contains(node),
            "given node does not belong to this arena"
        );
        Self {
            node: NonNull::from(node),
            arena: arena.clone(),
        }
    }

    /// Get the underlying arena
    pub const fn arena(&self) -> &AS::Rc<Arena<T, AS>> {
        &self.arena
    }

    /// Get this handle's node
    pub const fn node(&self) -> &Node<T, AS> {
        // SAFETY: when correctly created(according to Handle::new)
        // this should always be valid
        unsafe { self.node.as_ref() }
    }
}

impl<T, AS: AtomSpec> std::ops::Deref for Handle<T, AS> {
    type Target = Node<T, AS>;

    fn deref(&self) -> &Self::Target {
        self.node()
    }
}

/// A recursively printing wrapper over a node
pub struct DebugNode<'a, T, AS: AtomSpec>(pub &'a Node<T, AS>);

impl<T: fmt::Debug, AS: AtomSpec> fmt::Debug for DebugNode<'_, T, AS> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self(node) = self;

        f.debug_struct("Node")
            .field("index", &node.index)
            .field("value", &node.value)
            .field("children", &DebugChildren(node.children()))
            .finish()
    }
}

struct DebugChildren<'a, T, AS: AtomSpec>(Next<'a, T, AS>);

impl<T: fmt::Debug, AS: AtomSpec> fmt::Debug for DebugChildren<'_, T, AS> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list()
            .entries(self.0.clone().map(DebugNode))
            .finish()
    }
}
