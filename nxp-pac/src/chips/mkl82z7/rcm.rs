#[doc = "Reset Control Module."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Rcm {
    ptr: *mut u8,
}
unsafe impl Send for Rcm {}
unsafe impl Sync for Rcm {}
impl Rcm {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "System Reset Status Register 0."]
    #[inline(always)]
    pub const fn srs0(self) -> crate::common::Reg<regs::Srs0, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "System Reset Status Register 1."]
    #[inline(always)]
    pub const fn srs1(self) -> crate::common::Reg<regs::Srs1, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01usize) as _) }
    }
    #[doc = "Reset Pin Filter Control register."]
    #[inline(always)]
    pub const fn rpfc(self) -> crate::common::Reg<regs::Rpfc, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "Reset Pin Filter Width register."]
    #[inline(always)]
    pub const fn rpfw(self) -> crate::common::Reg<regs::Rpfw, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x05usize) as _) }
    }
    #[doc = "Force Mode Register."]
    #[inline(always)]
    pub const fn fm(self) -> crate::common::Reg<regs::Fm, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x06usize) as _) }
    }
    #[doc = "Mode Register."]
    #[inline(always)]
    pub const fn mr(self) -> crate::common::Reg<regs::Mr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x07usize) as _) }
    }
    #[doc = "Sticky System Reset Status Register 0."]
    #[inline(always)]
    pub const fn ssrs0(self) -> crate::common::Reg<regs::Ssrs0, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "Sticky System Reset Status Register 1."]
    #[inline(always)]
    pub const fn ssrs1(self) -> crate::common::Reg<regs::Ssrs1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x09usize) as _) }
    }
}
pub mod regs;
pub mod vals;
