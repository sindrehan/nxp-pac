#[doc = "VBAT register file."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Rfvbat {
    ptr: *mut u8,
}
unsafe impl Send for Rfvbat {}
unsafe impl Sync for Rfvbat {}
impl Rfvbat {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "VBAT register file register."]
    #[inline(always)]
    pub const fn reg(self, n: usize) -> crate::common::Reg<regs::Reg, crate::common::RW> {
        assert!(n < 8usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize + n * 4usize) as _) }
    }
}
pub mod regs;
