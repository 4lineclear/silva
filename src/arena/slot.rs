use std::cell::UnsafeCell;
use std::mem::MaybeUninit;
use std::sync::atomic::Ordering::{Acquire, Release};

use crate::atom::{Atom, AtomSpec};
use crate::{Index, Node};

pub struct Slot<T, AS: AtomSpec> {
    state: AS::Bool,
    slot: UnsafeCell<MaybeUninit<Node<T, AS>>>,
}

#[expect(clippy::non_send_fields_in_send_ty)]
unsafe impl<T, AS> Send for Slot<T, AS>
where
    AS: AtomSpec,
    T: Send,
{
}
unsafe impl<T, AS> Sync for Slot<T, AS>
where
    AS: AtomSpec,
    T: Send + Sync,
{
}

impl<T, AS: AtomSpec> Drop for Slot<T, AS> {
    fn drop(&mut self) {
        if self.state_mut() {
            // SAFETY: slot is confirmed to be init
            unsafe { self.slot.get_mut().assume_init_drop() };
        }
    }
}

impl<T, AS: AtomSpec> Slot<T, AS> {
    /// get the node if it is init
    pub fn get(&self) -> Option<&Node<T, AS>> {
        // SAFETY: state is checked
        self.state().then(|| unsafe { self.get_unchecked() })
    }

    /// gets slot
    ///
    /// # Safety
    ///
    /// `slot` must be initialized
    pub unsafe fn get_unchecked(&self) -> &Node<T, AS> {
        // SAFETY: upheld by caller
        unsafe { (*self.slot.get()).assume_init_ref() }
    }

    /// write the given node to the slot
    ///
    /// # Safety
    ///
    /// The slot must be uninitialized, `parent` should be from the arena
    /// this slot belongs to
    pub unsafe fn write(
        &self,
        index: Index,
        value: T,
        parent: Option<&Node<T, AS>>,
    ) -> &Node<T, AS> {
        // SAFETY: upheld by caller
        unsafe { (*self.slot.get()).write(Node::new(index, parent, value)) };
        if let Some(parent) = parent {
            unsafe { parent.set_child(UnsafeCell::raw_get(&raw const self.slot).cast()) };
        }
        self.state.store(true, Release);

        // SAFETY: has been init above
        unsafe { self.get_unchecked() }
    }

    fn state(&self) -> bool {
        self.state.load(Acquire)
    }

    fn state_mut(&mut self) -> bool {
        *self.state.get_mut()
    }
}
