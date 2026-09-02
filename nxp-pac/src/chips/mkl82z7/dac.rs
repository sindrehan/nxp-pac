#[doc = "12-Bit Digital-to-Analog Converter."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Dac {
    ptr: *mut u8,
}
unsafe impl Send for Dac {}
unsafe impl Sync for Dac {}
impl Dac {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "DAC Data Low Register."]
    #[inline(always)]
    pub const fn datl(self, n: usize) -> crate::common::Reg<regs::Datl, crate::common::RW> {
        assert!(n < 16usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize + n * 2usize) as _) }
    }
    #[doc = "DAC Data High Register."]
    #[inline(always)]
    pub const fn dath(self, n: usize) -> crate::common::Reg<regs::Dath, crate::common::RW> {
        assert!(n < 16usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01usize + n * 2usize) as _) }
    }
    #[doc = "DAC Status Register."]
    #[inline(always)]
    pub const fn sr(self) -> crate::common::Reg<regs::Sr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize) as _) }
    }
    #[doc = "DAC Control Register."]
    #[inline(always)]
    pub const fn c0(self) -> crate::common::Reg<regs::C0, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x21usize) as _) }
    }
    #[doc = "DAC Control Register 1."]
    #[inline(always)]
    pub const fn c1(self) -> crate::common::Reg<regs::C1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x22usize) as _) }
    }
    #[doc = "DAC Control Register 2."]
    #[inline(always)]
    pub const fn c2(self) -> crate::common::Reg<regs::C2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x23usize) as _) }
    }
}
pub mod regs;
pub mod vals;
