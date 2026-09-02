#[doc = "MTB data watchpoint and trace."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Mtbdwt {
    ptr: *mut u8,
}
unsafe impl Send for Mtbdwt {}
unsafe impl Sync for Mtbdwt {}
impl Mtbdwt {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "MTB DWT Control Register."]
    #[inline(always)]
    pub const fn ctrl(self) -> crate::common::Reg<regs::Ctrl, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "MTB_DWT Comparator Register."]
    #[inline(always)]
    pub const fn comp(self, n: usize) -> crate::common::Reg<regs::Comp, crate::common::RW> {
        assert!(n < 2usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize + n * 16usize) as _) }
    }
    #[doc = "MTB_DWT Comparator Mask Register."]
    #[inline(always)]
    pub const fn mask(self, n: usize) -> crate::common::Reg<regs::Mask, crate::common::RW> {
        assert!(n < 2usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x24usize + n * 16usize) as _) }
    }
    #[doc = "MTB_DWT Comparator Function Register 0."]
    #[inline(always)]
    pub const fn fct0(self) -> crate::common::Reg<regs::Fct0, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x28usize) as _) }
    }
    #[doc = "MTB_DWT Comparator Function Register 1."]
    #[inline(always)]
    pub const fn fct1(self) -> crate::common::Reg<regs::Fct1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x38usize) as _) }
    }
    #[doc = "MTB_DWT Trace Buffer Control Register."]
    #[inline(always)]
    pub const fn tbctrl(self) -> crate::common::Reg<regs::Tbctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0200usize) as _) }
    }
    #[doc = "Device Configuration Register."]
    #[inline(always)]
    pub const fn devicecfg(self) -> crate::common::Reg<regs::Devicecfg, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0fc8usize) as _) }
    }
    #[doc = "Device Type Identifier Register."]
    #[inline(always)]
    pub const fn devicetypid(self) -> crate::common::Reg<regs::Devicetypid, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0fccusize) as _) }
    }
    #[doc = "Peripheral ID Register."]
    #[inline(always)]
    pub const fn periphid(self, n: usize) -> crate::common::Reg<regs::Periphid, crate::common::R> {
        assert!(n < 8usize);
        unsafe {
            crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0fd0usize + n * 4usize) as _)
        }
    }
    #[doc = "Component ID Register."]
    #[inline(always)]
    pub const fn compid(self, n: usize) -> crate::common::Reg<regs::Compid, crate::common::R> {
        assert!(n < 4usize);
        unsafe {
            crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ff0usize + n * 4usize) as _)
        }
    }
}
pub mod regs;
pub mod vals;
