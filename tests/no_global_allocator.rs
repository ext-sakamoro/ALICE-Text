//! Linking the library leaves the program's global allocator to the program
//!
//! This test binary links alice-text and sets its own global allocator, which counts allocations. A
//! second `#[global_allocator]` anywhere in the link (the library choosing one) is a compile error
//! here, so the test does not build. The count proves the program's allocator is the one in use. It
//! holds with every feature, `mimalloc` included (that feature sets the CLI's allocator, not the
//! library's).

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

struct Counting;

static ALLOCATIONS: AtomicUsize = AtomicUsize::new(0);

// SAFETY: every call is passed on to the system allocator unchanged; only a counter is added
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        // SAFETY: the caller's contract for `alloc` is the contract of `System.alloc`
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: `ptr` came from `alloc` above, which is `System.alloc` with the same layout
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

#[test]
fn the_programs_allocator_serves_the_librarys_allocations() {
    let before = ALLOCATIONS.load(Ordering::Relaxed);
    // a library call that allocates its result
    let composed = alice_text::to_nfc("e\u{301}");
    assert_eq!(composed, "\u{e9}");
    let after = ALLOCATIONS.load(Ordering::Relaxed);
    assert!(
        after > before,
        "the library's allocation did not reach the program's allocator ({before} -> {after})"
    );
}
