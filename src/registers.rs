pub struct RegisterBlock {
    base: *mut u8,
}

impl RegisterBlock {

    pub const unsafe fn from_addr(base: usize) -> Self {
        Self { base: base as *mut u8 }
    }

    #[inline]
    pub unsafe fn read_u32(&self, offset: usize) -> u32 {
        debug_assert_eq!(offset & 0b11, 0, "u32 read requires 4-byte alignment");
        let p = unsafe { self.base.add(offset).cast::<u32>() };
        unsafe { core::ptr::read_volatile(p) }
    }

    #[inline]
    pub unsafe fn write_u32(&self, offset: usize, value: u32) {
        debug_assert_eq!(offset & 0b11, 0, "u32 write requires 4-byte alignment");
        let p = unsafe { self.base.add(offset).cast::<u32>() };
        unsafe { core::ptr::write_volatile(p, value) };
    }

    #[inline]
    pub const fn as_ptr(&self) -> *mut u8 {
        self.base
    }
}
