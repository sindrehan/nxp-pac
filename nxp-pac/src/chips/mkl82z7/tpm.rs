#[doc = "Timer/PWM Module."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Tpm {
    ptr: *mut u8,
}
unsafe impl Send for Tpm {}
unsafe impl Sync for Tpm {}
impl Tpm {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Status and Control."]
    #[inline(always)]
    pub const fn sc(self) -> crate::common::Reg<regs::Sc, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "Counter."]
    #[inline(always)]
    pub const fn cnt(self) -> crate::common::Reg<regs::Cnt, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "Modulo."]
    #[inline(always)]
    pub const fn mod_(self) -> crate::common::Reg<regs::Mod, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "Channel (n) Status and Control."]
    #[inline(always)]
    pub const fn csc(self, n: usize) -> crate::common::Reg<regs::Csc, crate::common::RW> {
        assert!(n < 6usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize + n * 8usize) as _) }
    }
    #[doc = "Channel (n) Value."]
    #[inline(always)]
    pub const fn cv(self, n: usize) -> crate::common::Reg<regs::Cv, crate::common::RW> {
        assert!(n < 6usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize + n * 8usize) as _) }
    }
    #[doc = "Capture and Compare Status."]
    #[inline(always)]
    pub const fn status(self) -> crate::common::Reg<regs::Status, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x50usize) as _) }
    }
    #[doc = "Combine Channel Register."]
    #[inline(always)]
    pub const fn combine(self) -> crate::common::Reg<regs::Combine, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x64usize) as _) }
    }
    #[doc = "Channel Polarity."]
    #[inline(always)]
    pub const fn pol(self) -> crate::common::Reg<regs::Pol, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x70usize) as _) }
    }
    #[doc = "Filter Control."]
    #[inline(always)]
    pub const fn filter(self) -> crate::common::Reg<regs::Filter, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x78usize) as _) }
    }
    #[doc = "Configuration."]
    #[inline(always)]
    pub const fn conf(self) -> crate::common::Reg<regs::Conf, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x84usize) as _) }
    }
}
pub mod regs;
pub mod vals;
