#[doc = "Inter-Integrated Circuit."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct I2c {
    ptr: *mut u8,
}
unsafe impl Send for I2c {}
unsafe impl Sync for I2c {}
impl I2c {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "I2C Address Register 1."]
    #[inline(always)]
    pub const fn a1(self) -> crate::common::Reg<regs::A1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "I2C Frequency Divider register."]
    #[inline(always)]
    pub const fn f(self) -> crate::common::Reg<regs::F, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01usize) as _) }
    }
    #[doc = "I2C Control Register 1."]
    #[inline(always)]
    pub const fn c1(self) -> crate::common::Reg<regs::C1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02usize) as _) }
    }
    #[doc = "I2C Status register."]
    #[inline(always)]
    pub const fn s(self) -> crate::common::Reg<regs::S, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x03usize) as _) }
    }
    #[doc = "I2C Data I/O register."]
    #[inline(always)]
    pub const fn d(self) -> crate::common::Reg<regs::D, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "I2C Control Register 2."]
    #[inline(always)]
    pub const fn c2(self) -> crate::common::Reg<regs::C2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x05usize) as _) }
    }
    #[doc = "I2C Programmable Input Glitch Filter Register."]
    #[inline(always)]
    pub const fn flt(self) -> crate::common::Reg<regs::Flt, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x06usize) as _) }
    }
    #[doc = "I2C Range Address register."]
    #[inline(always)]
    pub const fn ra(self) -> crate::common::Reg<regs::Ra, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x07usize) as _) }
    }
    #[doc = "I2C SMBus Control and Status register."]
    #[inline(always)]
    pub const fn smb(self) -> crate::common::Reg<regs::Smb, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "I2C Address Register 2."]
    #[inline(always)]
    pub const fn a2(self) -> crate::common::Reg<regs::A2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x09usize) as _) }
    }
    #[doc = "I2C SCL Low Timeout Register High."]
    #[inline(always)]
    pub const fn slth(self) -> crate::common::Reg<regs::Slth, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ausize) as _) }
    }
    #[doc = "I2C SCL Low Timeout Register Low."]
    #[inline(always)]
    pub const fn sltl(self) -> crate::common::Reg<regs::Sltl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0busize) as _) }
    }
    #[doc = "I2C Status register 2."]
    #[inline(always)]
    pub const fn s2(self) -> crate::common::Reg<regs::S2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
}
pub mod regs;
pub mod vals;
