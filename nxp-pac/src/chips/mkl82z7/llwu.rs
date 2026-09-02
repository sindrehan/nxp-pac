#[doc = "Low leakage wakeup unit."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Llwu {
    ptr: *mut u8,
}
unsafe impl Send for Llwu {}
unsafe impl Sync for Llwu {}
impl Llwu {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "LLWU Pin Enable 1 register."]
    #[inline(always)]
    pub const fn pe(self, n: usize) -> crate::common::Reg<regs::Pe, crate::common::RW> {
        assert!(n < 8usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize + n * 1usize) as _) }
    }
    #[doc = "LLWU Module Enable register."]
    #[inline(always)]
    pub const fn me(self) -> crate::common::Reg<regs::Me, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "LLWU Pin Flag 1 register."]
    #[inline(always)]
    pub const fn pf(self, n: usize) -> crate::common::Reg<regs::Pf, crate::common::RW> {
        assert!(n < 4usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x09usize + n * 1usize) as _) }
    }
    #[doc = "LLWU Module Flag 5 register."]
    #[inline(always)]
    pub const fn mf5(self) -> crate::common::Reg<regs::Mf5, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0dusize) as _) }
    }
    #[doc = "LLWU Pin Filter 1 register."]
    #[inline(always)]
    pub const fn filt(self, n: usize) -> crate::common::Reg<regs::Filt, crate::common::RW> {
        assert!(n < 4usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0eusize + n * 1usize) as _) }
    }
}
pub mod regs;
pub mod vals;
