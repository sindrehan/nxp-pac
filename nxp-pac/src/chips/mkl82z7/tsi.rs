#[doc = "Touch sense input."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Tsi {
    ptr: *mut u8,
}
unsafe impl Send for Tsi {}
unsafe impl Sync for Tsi {}
impl Tsi {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "TSI General Control and Status Register."]
    #[inline(always)]
    pub const fn gencs(self) -> crate::common::Reg<regs::Gencs, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "TSI DATA Register."]
    #[inline(always)]
    pub const fn data(self) -> crate::common::Reg<regs::Data, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "TSI Threshold Register."]
    #[inline(always)]
    pub const fn tshd(self) -> crate::common::Reg<regs::Tshd, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
}
pub mod regs;
pub mod vals;
