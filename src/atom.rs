#![expect(clippy::missing_errors_doc)]

use std::borrow::Borrow;
use std::cell;
use std::ops::Add;
use std::ops::BitAnd;
use std::ops::BitOr;
use std::ops::BitXor;
use std::ops::Deref;
use std::ops::Sub;
use std::rc;
use std::sync::atomic::{self, Ordering};
use std::sync::{self};

// TODO: create a convertable method that goes between sync and non-sync versions.
// This of coarse would meen that the types used would have to have the same
// size, alignment, etc.

pub trait AtomSpec {
    type Rc<T>: AtomRc<T>;
    type Ptr<T>: AtomPtr<T>;

    type OnceLock<T>: AtomOnceLock<T>;

    type Bool: Atom<Data = bool>;

    type U8: AtomNum<Data = u8>;
    type I8: AtomNum<Data = i8>;

    type U16: AtomNum<Data = u16>;
    type I16: AtomNum<Data = i16>;

    type U32: AtomNum<Data = u32>;
    type I32: AtomNum<Data = i32>;

    type U64: AtomNum<Data = u64>;
    type I64: AtomNum<Data = i64>;

    type Usize: AtomNum<Data = usize>;
    type Isize: AtomNum<Data = isize>;
}

pub trait Atom {
    type Data: Copy;

    fn new(v: Self::Data) -> Self;
    fn into_inner(self) -> Self::Data;
    fn get_mut(&mut self) -> &mut Self::Data;

    fn load(&self, order: Ordering) -> Self::Data;
    fn store(&self, val: Self::Data, order: Ordering);
    fn swap(&self, val: Self::Data, order: Ordering) -> Self::Data;

    fn compare_exchange(
        &self,
        current: Self::Data,
        new: Self::Data,
        success: Ordering,
        failure: Ordering,
    ) -> Result<Self::Data, Self::Data>;

    fn compare_exchange_weak(
        &self,
        current: Self::Data,
        new: Self::Data,
        success: Ordering,
        failure: Ordering,
    ) -> Result<Self::Data, Self::Data>;

    fn fetch_update<F>(
        &self,
        set_order: Ordering,
        fetch_order: Ordering,
        f: F,
    ) -> Result<Self::Data, Self::Data>
    where
        F: FnMut(Self::Data) -> Option<Self::Data>;

    fn as_ptr(&self) -> *mut Self::Data;
}

pub trait AtomNum: Atom {
    const EMPTY: Self;

    fn fetch_add(&self, val: Self::Data, order: Ordering) -> Self::Data;
    fn fetch_sub(&self, val: Self::Data, order: Ordering) -> Self::Data;
    fn fetch_and(&self, val: Self::Data, order: Ordering) -> Self::Data;
    fn fetch_nand(&self, val: Self::Data, order: Ordering) -> Self::Data;
    fn fetch_or(&self, val: Self::Data, order: Ordering) -> Self::Data;
    fn fetch_xor(&self, val: Self::Data, order: Ordering) -> Self::Data;
    fn fetch_max(&self, val: Self::Data, order: Ordering) -> Self::Data;
    fn fetch_min(&self, val: Self::Data, order: Ordering) -> Self::Data;
}

pub trait AtomPtr<T>: Atom<Data = *mut T> {
    const NULL: Self;
}

pub trait AtomRc<T>: Clone + Deref<Target = T> + Borrow<T> {}

pub trait AtomOnceLock<T> {
    const EMPTY: Self;

    fn new() -> Self;
    fn get(&self) -> Option<&T>;
    fn get_mut(&mut self) -> Option<&mut T>;
    fn set(&self, value: T) -> Result<(), T>;
    fn get_or_init<F>(&self, f: F) -> &T
    where
        F: FnOnce() -> T;
    fn into_inner(self) -> Option<T>;
    fn take(&mut self) -> Option<T>;
}

pub struct Local;

pub struct Shared;

impl AtomSpec for Local {
    type Rc<T> = rc::Rc<T>;

    type Ptr<T> = cell::Cell<*mut T>;

    type OnceLock<T> = cell::OnceCell<T>;

    type Bool = cell::Cell<bool>;

    type U8 = cell::Cell<u8>;
    type I8 = cell::Cell<i8>;
    type U16 = cell::Cell<u16>;
    type I16 = cell::Cell<i16>;
    type U32 = cell::Cell<u32>;
    type I32 = cell::Cell<i32>;
    type U64 = cell::Cell<u64>;
    type I64 = cell::Cell<i64>;
    type Usize = cell::Cell<usize>;
    type Isize = cell::Cell<isize>;
}

impl AtomSpec for Shared {
    type Rc<T> = sync::Arc<T>;

    type Ptr<T> = atomic::AtomicPtr<T>;

    type OnceLock<T> = sync::OnceLock<T>;

    type Bool = atomic::AtomicBool;

    type U8 = atomic::AtomicU8;
    type I8 = atomic::AtomicI8;
    type U16 = atomic::AtomicU16;
    type I16 = atomic::AtomicI16;
    type U32 = atomic::AtomicU32;
    type I32 = atomic::AtomicI32;
    type U64 = atomic::AtomicU64;
    type I64 = atomic::AtomicI64;
    type Usize = atomic::AtomicUsize;
    type Isize = atomic::AtomicIsize;
}

impl<T> AtomPtr<T> for cell::Cell<*mut T> {
    const NULL: Self = Self::new(std::ptr::null_mut());
}

impl<T> AtomRc<T> for rc::Rc<T> {}

#[expect(clippy::use_self)]
impl<T> AtomOnceLock<T> for cell::OnceCell<T> {
    const EMPTY: Self = cell::OnceCell::new();

    fn new() -> Self {
        cell::OnceCell::new()
    }

    fn get(&self) -> Option<&T> {
        cell::OnceCell::get(self)
    }

    fn get_mut(&mut self) -> Option<&mut T> {
        cell::OnceCell::get_mut(self)
    }

    fn set(&self, value: T) -> Result<(), T> {
        cell::OnceCell::set(self, value)
    }

    fn get_or_init<F>(&self, f: F) -> &T
    where
        F: FnOnce() -> T,
    {
        cell::OnceCell::get_or_init(self, f)
    }

    fn into_inner(self) -> Option<T> {
        cell::OnceCell::into_inner(self)
    }

    fn take(&mut self) -> Option<T> {
        cell::OnceCell::take(self)
    }
}

impl<T> AtomPtr<T> for atomic::AtomicPtr<T> {
    const NULL: Self = Self::new(std::ptr::null_mut());
}

impl<T> AtomRc<T> for sync::Arc<T> {}

#[expect(clippy::use_self)]
impl<T> AtomOnceLock<T> for sync::OnceLock<T> {
    const EMPTY: Self = sync::OnceLock::new();

    fn new() -> Self {
        sync::OnceLock::new()
    }

    fn get(&self) -> Option<&T> {
        sync::OnceLock::get(self)
    }

    fn get_mut(&mut self) -> Option<&mut T> {
        sync::OnceLock::get_mut(self)
    }

    fn set(&self, value: T) -> Result<(), T> {
        sync::OnceLock::set(self, value)
    }

    fn get_or_init<F>(&self, f: F) -> &T
    where
        F: FnOnce() -> T,
    {
        sync::OnceLock::get_or_init(self, f)
    }

    fn into_inner(self) -> Option<T> {
        sync::OnceLock::into_inner(self)
    }

    fn take(&mut self) -> Option<T> {
        sync::OnceLock::take(self)
    }
}

macro_rules! impl_num {
    ($target:ty, $atomic:ty) => {
        impl_atom!($target, $atomic);

        impl AtomNum for $atomic {
            const EMPTY: Self = Self::new(0);

            fn fetch_add(&self, val: Self::Data, order: Ordering) -> Self::Data {
                <$atomic>::fetch_add(self, val, order)
            }

            fn fetch_sub(&self, val: Self::Data, order: Ordering) -> Self::Data {
                <$atomic>::fetch_sub(self, val, order)
            }

            fn fetch_and(&self, val: Self::Data, order: Ordering) -> Self::Data {
                <$atomic>::fetch_and(self, val, order)
            }

            fn fetch_nand(&self, val: Self::Data, order: Ordering) -> Self::Data {
                <$atomic>::fetch_nand(self, val, order)
            }

            fn fetch_or(&self, val: Self::Data, order: Ordering) -> Self::Data {
                <$atomic>::fetch_or(self, val, order)
            }

            fn fetch_xor(&self, val: Self::Data, order: Ordering) -> Self::Data {
                <$atomic>::fetch_xor(self, val, order)
            }

            fn fetch_max(&self, val: Self::Data, order: Ordering) -> Self::Data {
                <$atomic>::fetch_max(self, val, order)
            }

            fn fetch_min(&self, val: Self::Data, order: Ordering) -> Self::Data {
                <$atomic>::fetch_min(self, val, order)
            }
        }

        impl AtomNum for cell::Cell<$target> {
            const EMPTY: Self = Self::new(0);

            fn fetch_add(&self, val: Self::Data, _: Ordering) -> Self::Data {
                let old = cell::Cell::get(self);
                cell::Cell::set(self, old.add(val));
                old
            }

            fn fetch_sub(&self, val: Self::Data, _: Ordering) -> Self::Data {
                let old = cell::Cell::get(self);
                cell::Cell::set(self, old.sub(val));
                old
            }

            fn fetch_and(&self, val: Self::Data, _: Ordering) -> Self::Data {
                let old = cell::Cell::get(self);
                cell::Cell::set(self, old.bitand(val));
                old
            }

            fn fetch_nand(&self, val: Self::Data, _: Ordering) -> Self::Data {
                let old = cell::Cell::get(self);
                cell::Cell::set(self, !(old & val));
                old
            }

            fn fetch_or(&self, val: Self::Data, _: Ordering) -> Self::Data {
                let old = cell::Cell::get(self);
                cell::Cell::set(self, old.bitor(val));
                old
            }

            fn fetch_xor(&self, val: Self::Data, _: Ordering) -> Self::Data {
                let old = cell::Cell::get(self);
                cell::Cell::set(self, old.bitxor(val));
                old
            }

            fn fetch_max(&self, val: Self::Data, _: Ordering) -> Self::Data {
                let old = cell::Cell::get(self);
                cell::Cell::set(self, old.max(val));
                old
            }

            fn fetch_min(&self, val: Self::Data, _: Ordering) -> Self::Data {
                let old = cell::Cell::get(self);
                cell::Cell::set(self, old.min(val));
                old
            }
        }
    };
}

macro_rules! impl_atom {
    ($target:ty, $atomic:ty $(, $gen:ident)?) => {
        impl $(<$gen>)? Atom for $atomic {
            type Data = $target;

            fn new(v: Self::Data) -> Self {
                <$atomic>::new(v)
            }

            fn into_inner(self) -> Self::Data {
                <$atomic>::into_inner(self)
            }

            fn get_mut(&mut self) -> &mut Self::Data {
                <$atomic>::get_mut(self)
            }

            fn load(&self, order: Ordering) -> Self::Data {
                <$atomic>::load(self, order)
            }

            fn store(&self, val: Self::Data, order: Ordering) {
                <$atomic>::store(self, val, order)
            }

            fn swap(&self, val: Self::Data, order: Ordering) -> Self::Data {
                <$atomic>::swap(self, val, order)
            }

            fn compare_exchange(
                &self,
                current: Self::Data,
                new: Self::Data,
                success: Ordering,
                failure: Ordering,
            ) -> Result<Self::Data, Self::Data> {
                <$atomic>::compare_exchange(self, current, new, success, failure)
            }

            fn compare_exchange_weak(
                &self,
                current: Self::Data,
                new: Self::Data,
                success: Ordering,
                failure: Ordering,
            ) -> Result<Self::Data, Self::Data> {
                <$atomic>::compare_exchange_weak(self, current, new, success, failure)
            }

            fn fetch_update<F>(
                &self,
                set_order: Ordering,
                fetch_order: Ordering,
                f: F,
            ) -> Result<Self::Data, Self::Data>
            where
                F: FnMut(Self::Data) -> Option<Self::Data>,
            {
                <$atomic>::fetch_update(self, set_order, fetch_order, f)
            }

            fn as_ptr(&self) -> *mut Self::Data {
                <$atomic>::as_ptr(self)
            }
        }

        impl $(<$gen>)? Atom for cell::Cell<$target> {
            type Data = $target;

            fn new(v: Self::Data) -> Self {
                cell::Cell::new(v)
            }

            fn into_inner(self) -> Self::Data {
                cell::Cell::into_inner(self)
            }

            fn get_mut(&mut self) -> &mut Self::Data {
                cell::Cell::get_mut(self)
            }

            fn load(&self, _: Ordering) -> Self::Data {
                cell::Cell::get(self)
            }

            fn store(&self, val: Self::Data, _: Ordering) {
                cell::Cell::set(self, val)
            }

            fn swap(&self, val: Self::Data, _: Ordering) -> Self::Data {
                cell::Cell::replace(self, val)
            }

            fn compare_exchange(
                &self,
                current: Self::Data,
                new: Self::Data,
                _: Ordering,
                _: Ordering,
            ) -> Result<Self::Data, Self::Data> {
                let old = self.get();
                if old == current {
                    self.set(new);
                    Ok(old)
                } else {
                    Err(old)
                }
            }

            fn compare_exchange_weak(
                &self,
                current: Self::Data,
                new: Self::Data,
                _: Ordering,
                _: Ordering,
            ) -> Result<Self::Data, Self::Data> {
                let old = self.get();
                if old == current {
                    self.set(new);
                    Ok(old)
                } else {
                    Err(old)
                }
            }

            fn fetch_update<F>(
                &self,
                _: Ordering,
                _: Ordering,
                mut f: F,
            ) -> Result<Self::Data, Self::Data>
            where
                F: FnMut(Self::Data) -> Option<Self::Data>,
            {
                let old = cell::Cell::get(self);
                if let Some(value) = f(old) {
                    cell::Cell::set(self, value);
                    Ok(old)
                } else {
                    Err(old)
                }
            }

            fn as_ptr(&self) -> *mut Self::Data {
                cell::Cell::as_ptr(self)
            }
        }
    };
}

impl_atom!(bool, atomic::AtomicBool);

impl_num!(u8, atomic::AtomicU8);
impl_num!(i8, atomic::AtomicI8);

impl_num!(u16, atomic::AtomicU16);
impl_num!(i16, atomic::AtomicI16);

impl_num!(u32, atomic::AtomicU32);
impl_num!(i32, atomic::AtomicI32);

impl_num!(u64, atomic::AtomicU64);
impl_num!(i64, atomic::AtomicI64);

impl_num!(usize, atomic::AtomicUsize);
impl_num!(isize, atomic::AtomicIsize);

impl_atom!(*mut T, atomic::AtomicPtr<T>, T);
