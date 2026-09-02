#[doc = "System Mode Controller."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Smc {
    ptr: *mut u8,
}
unsafe impl Send for Smc {}
unsafe impl Sync for Smc {}
impl Smc {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Power Mode Protection register."]
    #[inline(always)]
    pub const fn pmprot(self) -> crate::common::Reg<regs::Pmprot, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "Power Mode Control register."]
    #[inline(always)]
    pub const fn pmctrl(self) -> crate::common::Reg<regs::Pmctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01usize) as _) }
    }
    #[doc = "Stop Control Register."]
    #[inline(always)]
    pub const fn stopctrl(self) -> crate::common::Reg<regs::Stopctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02usize) as _) }
    }
    #[doc = "Power Mode Status register."]
    #[inline(always)]
    pub const fn pmstat(self) -> crate::common::Reg<regs::Pmstat, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x03usize) as _) }
    }
}
pub mod regs;
pub mod vals;
