use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

use url::Url;

struct CountingAllocator;

static ALLOCATIONS: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        System.alloc(layout)
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        System.dealloc(ptr, layout)
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        System.realloc(ptr, layout, new_size)
    }
}

#[global_allocator]
static ALLOCATOR: CountingAllocator = CountingAllocator;

fn allocations_for_parse(input: &str) -> usize {
    let before = ALLOCATIONS.load(Ordering::Relaxed);
    let url = Url::parse(input).unwrap();
    let after = ALLOCATIONS.load(Ordering::Relaxed);
    assert!(url.host().is_some());
    after - before
}

#[test]
fn ipv4_host_parsing_does_not_add_allocation() {
    // Warm up lazy data used by the first parse.
    let _ = Url::parse("http://192.168.0.1/").unwrap();

    let ipv4 = allocations_for_parse("http://192.168.0.1/");
    let domain = allocations_for_parse("http://example.com/");
    assert_eq!(
        ipv4, domain,
        "parsing an IPv4 host allocated more than parsing a domain"
    );
}
