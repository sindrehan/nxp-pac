#[doc = "Periodic Interrupt Timer."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pit {
    ptr: *mut u8,
}
unsafe impl Send for Pit {}
unsafe impl Sync for Pit {}
impl Pit {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "PIT Module Control Register."]
    #[inline(always)]
    pub const fn mcr(self) -> crate::common::Reg<regs::Mcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "PIT Upper Lifetime Timer Register."]
    #[inline(always)]
    pub const fn ltmr64h(self) -> crate::common::Reg<regs::Ltmr64h, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xe0usize) as _) }
    }
    #[doc = "PIT Lower Lifetime Timer Register."]
    #[inline(always)]
    pub const fn ltmr64l(self) -> crate::common::Reg<regs::Ltmr64l, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xe4usize) as _) }
    }
    #[doc = "Timer Load Value Register."]
    #[inline(always)]
    pub const fn ldval(self, n: usize) -> crate::common::Reg<regs::Ldval, crate::common::RW> {
        assert!(n < 4usize);
        unsafe {
            crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0100usize + n * 16usize) as _)
        }
    }
    #[doc = "Current Timer Value Register."]
    #[inline(always)]
    pub const fn cval(self, n: usize) -> crate::common::Reg<regs::Cval, crate::common::R> {
        assert!(n < 4usize);
        unsafe {
            crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0104usize + n * 16usize) as _)
        }
    }
    #[doc = "Timer Control Register."]
    #[inline(always)]
    pub const fn tctrl(self, n: usize) -> crate::common::Reg<regs::Tctrl, crate::common::RW> {
        assert!(n < 4usize);
        unsafe {
            crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0108usize + n * 16usize) as _)
        }
    }
    #[doc = "Timer Flag Register."]
    #[inline(always)]
    pub const fn tflg(self, n: usize) -> crate::common::Reg<regs::Tflg, crate::common::RW> {
        assert!(n < 4usize);
        unsafe {
            crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x010cusize + n * 16usize) as _)
        }
    }
}
pub mod regs;
