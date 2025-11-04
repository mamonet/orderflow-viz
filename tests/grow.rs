// tests/grow.rs
// Model the memory.grow detachment: a view built before an allocation is stale;
// re-fetching ptr/len after the alloc gives a valid view again.
//
// Native tests can't trigger a real WebAssembly memory.grow, so we model the JS
// protocol: mem_generation() is the staleness signal, buffer_ptr()/buffer_len()
// are the re-fetch. The invariant under test is the contract JS relies on.

use wasm_image_pipeline::boundary::{alloc, buffer_len, buffer_ptr, free, mem_generation};

#[test]
fn view_before_growing_alloc_is_stale_then_refetch_is_valid() {
    // First allocation: JS would build a Uint8Array over (ptr1, len1) here.
    let ptr1 = alloc(16);
    let len1 = buffer_len();
    let gen1 = mem_generation();
    assert_eq!(len1, 16);
    unsafe {
        std::slice::from_raw_parts_mut(ptr1, len1).fill(0xAA);
    }

    // A second allocation stands in for a call that grows linear memory. In the
    // browser this swaps memory.buffer and detaches the array from step 1.
    let ptr2 = alloc(64);
    let gen2 = mem_generation();

    // Staleness signal: generation moved, so the step-1 view must be discarded.
    assert_ne!(gen1, gen2, "alloc must bump the generation JS guards against");

    // Re-fetch: this is what JS must do before touching pixels again.
    let ptr = buffer_ptr() as *mut u8;
    let len = buffer_len();
    assert_eq!(ptr, ptr2);
    assert_eq!(len, 64);

    // The refreshed view reads and writes valid memory.
    unsafe {
        let view = std::slice::from_raw_parts_mut(ptr, len);
        view.fill(0x11);
        assert!(view.iter().all(|&b| b == 0x11));
    }

    // Reclaim both buffers (the first was orphaned when CUR moved to ptr2).
    free(ptr1, 16);
    free(ptr2, 64);
}
