#[doc = "Core Platform Miscellaneous Control Module."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Mcm {
    ptr: *mut u8,
}
unsafe impl Send for Mcm {}
unsafe impl Sync for Mcm {}
impl Mcm {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Crossbar Switch (AXBS) Slave Configuration."]
    #[inline(always)]
    pub const fn plasc(self) -> crate::common::Reg<regs::Plasc, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "Crossbar Switch (AXBS) Master Configuration."]
    #[inline(always)]
    pub const fn plamc(self) -> crate::common::Reg<regs::Plamc, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ausize) as _) }
    }
    #[doc = "Platform Control Register."]
    #[inline(always)]
    pub const fn placr(self) -> crate::common::Reg<regs::Placr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "Compute Operation Control Register."]
    #[inline(always)]
    pub const fn cpo(self) -> crate::common::Reg<regs::Cpo, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x40usize) as _) }
    }
}
pub mod regs;
pub mod vals;
