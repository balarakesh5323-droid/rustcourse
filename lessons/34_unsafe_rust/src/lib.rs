use std::mem::MaybeUninit;
use std::slice;

/// Safe wrapper over raw pointer slicing (`std::slice::from_raw_parts_mut`),
/// returning `None` instead of panicking or causing UB when `mid > values.len()`.
pub fn split_at_mut_safe<T>(values: &mut [T], mid: usize) -> Option<(&mut [T], &mut [T])> {
    let len = values.len();
    if mid > len {
        return None;
    }
    let ptr = values.as_mut_ptr();
    // SAFETY:
    // 1. `ptr` comes from a valid mutable slice of `len` contiguous initialized `T`s.
    // 2. `mid <= len`, so `0..mid` and `mid..len` are strictly within bounds and disjoint.
    // 3. The input `&mut [T]` borrow prevents any aliasing references for the returned lifetime.
    unsafe {
        Some((
            slice::from_raw_parts_mut(ptr, mid),
            slice::from_raw_parts_mut(ptr.add(mid), len - mid),
        ))
    }
}

/// Low-level fixed-capacity ring buffer backed by `Box<[MaybeUninit<T>]>`
/// exposing a 100% safe public API with documented `// SAFETY:` invariants.
pub struct FixedRing<T> {
    buf: Box<[MaybeUninit<T>]>,
    head: usize,
    len: usize,
}

impl<T> FixedRing<T> {
    pub fn with_capacity(cap: usize) -> Result<Self, &'static str> {
        if cap == 0 {
            return Err("ring capacity must be >= 1");
        }
        let mut vec = Vec::with_capacity(cap);
        vec.resize_with(cap, MaybeUninit::uninit);
        Ok(Self {
            buf: vec.into_boxed_slice(),
            head: 0,
            len: 0,
        })
    }

    pub fn capacity(&self) -> usize {
        self.buf.len()
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn push(&mut self, value: T) -> Result<(), T> {
        if self.len == self.capacity() {
            return Err(value);
        }
        let tail = (self.head + self.len) % self.capacity();
        self.buf[tail].write(value);
        self.len += 1;
        Ok(())
    }

    pub fn pop(&mut self) -> Option<T> {
        if self.len == 0 {
            return None;
        }
        let idx = self.head;
        self.head = (self.head + 1) % self.capacity();
        self.len -= 1;
        // SAFETY:
        // Slot `idx` was initialized by `MaybeUninit::write` when `len` was incremented,
        // and advancing `head` + decrementing `len` transfers ownership once without double-read.
        Some(unsafe { self.buf[idx].assume_init_read() })
    }
}

impl<T> Drop for FixedRing<T> {
    fn drop(&mut self) {
        while self.pop().is_some() {}
    }
}

/// Unsafe trait: implementors must guarantee every all-zero bit pattern is a valid `Self`.
///
/// # Safety
/// Implementing this trait for types containing `bool`, `NonZero*`, enums without a 0 discriminant,
/// or references/pointers is Undefined Behavior.
pub unsafe trait ZeroSafe: Copy {}

// SAFETY: `u8` and `u64` accept all bit patterns including all-zeros.
unsafe impl ZeroSafe for u8 {}
unsafe impl ZeroSafe for u64 {}

pub fn zeroed_copy<T: ZeroSafe>() -> T {
    // SAFETY: `T: ZeroSafe` upholds the contract that all-zero bytes are valid for `T`.
    unsafe { std::mem::zeroed() }
}

/// Edition 2024 FFI export syntax (`#[unsafe(no_mangle)]`).
#[unsafe(no_mangle)]
pub extern "C" fn rustvault_ffi_add(a: i32, b: i32) -> i32 {
    a.wrapping_add(b)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    #[test]
    fn split_at_mut_safe_handles_disjoint_slices_and_bounds() {
        let mut data = [1, 2, 3, 4, 5];
        assert!(split_at_mut_safe(&mut data, 6).is_none());
        let (left, right) = split_at_mut_safe(&mut data, 2).expect("in bounds");
        left[0] = 10;
        right[2] = 50;
        assert_eq!(data, [10, 2, 3, 4, 50]);
    }

    #[test]
    fn fixed_ring_drops_every_initialized_item_exactly_once() {
        struct DropCounter(Arc<AtomicUsize>);
        impl Drop for DropCounter {
            fn drop(&mut self) {
                self.0.fetch_add(1, Ordering::SeqCst);
            }
        }

        let drops = Arc::new(AtomicUsize::new(0));
        {
            let mut ring = FixedRing::with_capacity(3).expect("cap");
            ring.push(DropCounter(Arc::clone(&drops))).ok();
            ring.push(DropCounter(Arc::clone(&drops))).ok();
            let popped = ring.pop();
            assert!(popped.is_some());
            drop(popped);
            assert_eq!(drops.load(Ordering::SeqCst), 1);
            ring.push(DropCounter(Arc::clone(&drops))).ok();
            ring.push(DropCounter(Arc::clone(&drops))).ok();
            assert!(ring.push(DropCounter(Arc::clone(&drops))).is_err());
            // The rejected push drops its own temporary DropCounter (`drops == 2`).
        }
        // Remaining 3 initialized elements inside `ring` drop cleanly (`drops == 5`).
        assert_eq!(drops.load(Ordering::SeqCst), 5);
    }

    #[test]
    fn zero_safe_and_ffi_add_work() {
        let z: u64 = zeroed_copy();
        assert_eq!(z, 0);
        assert_eq!(rustvault_ffi_add(20, 22), 42);
    }
}
