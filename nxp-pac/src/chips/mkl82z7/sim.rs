#[doc = "System Integration Module."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Sim {
    ptr: *mut u8,
}
unsafe impl Send for Sim {}
unsafe impl Sync for Sim {}
impl Sim {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "System Options Register 1."]
    #[inline(always)]
    pub const fn sopt1(self) -> crate::common::Reg<regs::Sopt1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "System Options Register 2."]
    #[inline(always)]
    pub const fn sopt2(self) -> crate::common::Reg<regs::Sopt2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1004usize) as _) }
    }
    #[doc = "System Options Register 5."]
    #[inline(always)]
    pub const fn sopt5(self) -> crate::common::Reg<regs::Sopt5, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1010usize) as _) }
    }
    #[doc = "System Options Register 7."]
    #[inline(always)]
    pub const fn sopt7(self) -> crate::common::Reg<regs::Sopt7, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1018usize) as _) }
    }
    #[doc = "System Options Register 9."]
    #[inline(always)]
    pub const fn sopt9(self) -> crate::common::Reg<regs::Sopt9, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1020usize) as _) }
    }
    #[doc = "System Device Identification Register."]
    #[inline(always)]
    pub const fn sdid(self) -> crate::common::Reg<regs::Sdid, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1024usize) as _) }
    }
    #[doc = "System Clock Gating Control Register 4."]
    #[inline(always)]
    pub const fn scgc4(self) -> crate::common::Reg<regs::Scgc4, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1034usize) as _) }
    }
    #[doc = "System Clock Gating Control Register 5."]
    #[inline(always)]
    pub const fn scgc5(self) -> crate::common::Reg<regs::Scgc5, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1038usize) as _) }
    }
    #[doc = "System Clock Gating Control Register 6."]
    #[inline(always)]
    pub const fn scgc6(self) -> crate::common::Reg<regs::Scgc6, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x103cusize) as _) }
    }
    #[doc = "System Clock Gating Control Register 7."]
    #[inline(always)]
    pub const fn scgc7(self) -> crate::common::Reg<regs::Scgc7, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1040usize) as _) }
    }
    #[doc = "System Clock Divider Register 1."]
    #[inline(always)]
    pub const fn clkdiv1(self) -> crate::common::Reg<regs::Clkdiv1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1044usize) as _) }
    }
    #[doc = "System Clock Divider Register 2."]
    #[inline(always)]
    pub const fn clkdiv2(self) -> crate::common::Reg<regs::Clkdiv2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1048usize) as _) }
    }
    #[doc = "Flash Configuration Register 1."]
    #[inline(always)]
    pub const fn fcfg1(self) -> crate::common::Reg<regs::Fcfg1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x104cusize) as _) }
    }
    #[doc = "Flash Configuration Register 2."]
    #[inline(always)]
    pub const fn fcfg2(self) -> crate::common::Reg<regs::Fcfg2, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1050usize) as _) }
    }
    #[doc = "Unique Identification Register High."]
    #[inline(always)]
    pub const fn uidh(self) -> crate::common::Reg<regs::Uidh, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1054usize) as _) }
    }
    #[doc = "Unique Identification Register Mid-High."]
    #[inline(always)]
    pub const fn uidmh(self) -> crate::common::Reg<regs::Uidmh, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1058usize) as _) }
    }
    #[doc = "Unique Identification Register Mid Low."]
    #[inline(always)]
    pub const fn uidml(self) -> crate::common::Reg<regs::Uidml, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x105cusize) as _) }
    }
    #[doc = "Unique Identification Register Low."]
    #[inline(always)]
    pub const fn uidl(self) -> crate::common::Reg<regs::Uidl, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1060usize) as _) }
    }
    #[doc = "System Clock Divider Register 3."]
    #[inline(always)]
    pub const fn clkdiv3(self) -> crate::common::Reg<regs::Clkdiv3, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1064usize) as _) }
    }
    #[doc = "Misc Control Register."]
    #[inline(always)]
    pub const fn miscctrl(self) -> crate::common::Reg<regs::Miscctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x106cusize) as _) }
    }
    #[doc = "Secure Key Register 0."]
    #[inline(always)]
    pub const fn seckey0(self) -> crate::common::Reg<regs::Seckey0, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1090usize) as _) }
    }
    #[doc = "Secure Key Register 1."]
    #[inline(always)]
    pub const fn seckey1(self) -> crate::common::Reg<regs::Seckey1, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1094usize) as _) }
    }
    #[doc = "Secure Key Register 2."]
    #[inline(always)]
    pub const fn seckey2(self) -> crate::common::Reg<regs::Seckey2, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1098usize) as _) }
    }
    #[doc = "Secure Key Register 3."]
    #[inline(always)]
    pub const fn seckey3(self) -> crate::common::Reg<regs::Seckey3, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x109cusize) as _) }
    }
}
pub mod regs;
pub mod vals;
