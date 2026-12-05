struct ProfileAlloc;
unsafe impl std::alloc::GlobalAlloc for ProfileAlloc {
    unsafe fn alloc(&self, l: std::alloc::Layout) -> *mut u8 {
        rustui::gpui::rp_probe::alloc(l.size());
        unsafe { std::alloc::System.alloc(l) }
    }
    unsafe fn alloc_zeroed(&self, l: std::alloc::Layout) -> *mut u8 {
        rustui::gpui::rp_probe::alloc(l.size());
        unsafe { std::alloc::System.alloc_zeroed(l) }
    }
    unsafe fn realloc(&self, p: *mut u8, l: std::alloc::Layout, s: usize) -> *mut u8 {
        rustui::gpui::rp_probe::alloc(s);
        unsafe { std::alloc::System.realloc(p, l, s) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: std::alloc::Layout) {
        unsafe { std::alloc::System.dealloc(p, l) }
    }
}
#[global_allocator]
static PROFILE_ALLOC: ProfileAlloc = ProfileAlloc;
