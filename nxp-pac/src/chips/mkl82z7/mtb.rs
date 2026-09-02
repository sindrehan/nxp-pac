#[doc = "Micro Trace Buffer."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Mtb {
    ptr: *mut u8,
}
unsafe impl Send for Mtb {}
unsafe impl Sync for Mtb {}
impl Mtb {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "MTB Position Register."]
    #[inline(always)]
    pub const fn position(self) -> crate::common::Reg<regs::Position, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "MTB Master Register."]
    #[inline(always)]
    pub const fn master(self) -> crate::common::Reg<regs::Master, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "MTB Flow Register."]
    #[inline(always)]
    pub const fn flow(self) -> crate::common::Reg<regs::Flow, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "MTB Base Register."]
    #[inline(always)]
    pub const fn base(self) -> crate::common::Reg<regs::Base, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "Integration Mode Control Register."]
    #[inline(always)]
    pub const fn modectrl(self) -> crate::common::Reg<regs::Modectrl, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0f00usize) as _) }
    }
    #[doc = "Claim TAG Set Register."]
    #[inline(always)]
    pub const fn tagset(self) -> crate::common::Reg<regs::Tagset, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0fa0usize) as _) }
    }
    #[doc = "Claim TAG Clear Register."]
    #[inline(always)]
    pub const fn tagclear(self) -> crate::common::Reg<regs::Tagclear, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0fa4usize) as _) }
    }
    #[doc = "Lock Access Register."]
    #[inline(always)]
    pub const fn lockaccess(self) -> crate::common::Reg<regs::Lockaccess, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0fb0usize) as _) }
    }
    #[doc = "Lock Status Register."]
    #[inline(always)]
    pub const fn lockstat(self) -> crate::common::Reg<regs::Lockstat, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0fb4usize) as _) }
    }
    #[doc = "Authentication Status Register."]
    #[inline(always)]
    pub const fn authstat(self) -> crate::common::Reg<regs::Authstat, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0fb8usize) as _) }
    }
    #[doc = "Device Architecture Register."]
    #[inline(always)]
    pub const fn devicearch(self) -> crate::common::Reg<regs::Devicearch, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0fbcusize) as _) }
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
