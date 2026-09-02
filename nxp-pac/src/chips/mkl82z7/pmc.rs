#[doc = "Power Management Controller."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pmc {
    ptr: *mut u8,
}
unsafe impl Send for Pmc {}
unsafe impl Sync for Pmc {}
impl Pmc {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Low Voltage Detect Status And Control 1 register."]
    #[inline(always)]
    pub const fn lvdsc1(self) -> crate::common::Reg<regs::Lvdsc1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "Low Voltage Detect Status And Control 2 register."]
    #[inline(always)]
    pub const fn lvdsc2(self) -> crate::common::Reg<regs::Lvdsc2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01usize) as _) }
    }
    #[doc = "Regulator Status And Control register."]
    #[inline(always)]
    pub const fn regsc(self) -> crate::common::Reg<regs::Regsc, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02usize) as _) }
    }
    #[doc = "High Voltage Detect Status And Control 1 register."]
    #[inline(always)]
    pub const fn hvdsc1(self) -> crate::common::Reg<regs::Hvdsc1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0busize) as _) }
    }
}
pub mod regs;
pub mod vals;
