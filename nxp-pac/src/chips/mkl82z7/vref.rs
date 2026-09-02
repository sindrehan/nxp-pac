#[doc = "Voltage Reference."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Vref {
    ptr: *mut u8,
}
unsafe impl Send for Vref {}
unsafe impl Sync for Vref {}
impl Vref {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "VREF Trim Register."]
    #[inline(always)]
    pub const fn trm(self) -> crate::common::Reg<regs::Trm, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "VREF Status and Control Register."]
    #[inline(always)]
    pub const fn sc(self) -> crate::common::Reg<regs::Sc, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01usize) as _) }
    }
}
pub mod regs;
pub mod vals;
