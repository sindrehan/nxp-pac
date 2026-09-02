#[doc = "AIPS-Lite Bridge."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Aips {
    ptr: *mut u8,
}
unsafe impl Send for Aips {}
unsafe impl Sync for Aips {}
impl Aips {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Master Privilege Register A."]
    #[inline(always)]
    pub const fn mpra(self) -> crate::common::Reg<regs::Mpra, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "Peripheral Access Control Register."]
    #[inline(always)]
    pub const fn pacra(self) -> crate::common::Reg<regs::Pacra, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize) as _) }
    }
    #[doc = "Peripheral Access Control Register."]
    #[inline(always)]
    pub const fn pacrb(self) -> crate::common::Reg<regs::Pacrb, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x24usize) as _) }
    }
    #[doc = "Peripheral Access Control Register."]
    #[inline(always)]
    pub const fn pacrc(self) -> crate::common::Reg<regs::Pacrc, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x28usize) as _) }
    }
    #[doc = "Peripheral Access Control Register."]
    #[inline(always)]
    pub const fn pacrd(self) -> crate::common::Reg<regs::Pacrd, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2cusize) as _) }
    }
    #[doc = "Peripheral Access Control Register."]
    #[inline(always)]
    pub const fn pacre(self) -> crate::common::Reg<regs::Pacre, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x40usize) as _) }
    }
    #[doc = "Peripheral Access Control Register."]
    #[inline(always)]
    pub const fn pacrf(self) -> crate::common::Reg<regs::Pacrf, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x44usize) as _) }
    }
    #[doc = "Peripheral Access Control Register."]
    #[inline(always)]
    pub const fn pacrg(self) -> crate::common::Reg<regs::Pacrg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x48usize) as _) }
    }
    #[doc = "Peripheral Access Control Register."]
    #[inline(always)]
    pub const fn pacrh(self) -> crate::common::Reg<regs::Pacrh, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x4cusize) as _) }
    }
    #[doc = "Peripheral Access Control Register."]
    #[inline(always)]
    pub const fn pacri(self) -> crate::common::Reg<regs::Pacri, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x50usize) as _) }
    }
    #[doc = "Peripheral Access Control Register."]
    #[inline(always)]
    pub const fn pacrj(self) -> crate::common::Reg<regs::Pacrj, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x54usize) as _) }
    }
    #[doc = "Peripheral Access Control Register."]
    #[inline(always)]
    pub const fn pacrk(self) -> crate::common::Reg<regs::Pacrk, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x58usize) as _) }
    }
    #[doc = "Peripheral Access Control Register."]
    #[inline(always)]
    pub const fn pacrl(self) -> crate::common::Reg<regs::Pacrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x5cusize) as _) }
    }
    #[doc = "Peripheral Access Control Register."]
    #[inline(always)]
    pub const fn pacrm(self) -> crate::common::Reg<regs::Pacrm, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x60usize) as _) }
    }
    #[doc = "Peripheral Access Control Register."]
    #[inline(always)]
    pub const fn pacrn(self) -> crate::common::Reg<regs::Pacrn, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x64usize) as _) }
    }
    #[doc = "Peripheral Access Control Register."]
    #[inline(always)]
    pub const fn pacro(self) -> crate::common::Reg<regs::Pacro, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x68usize) as _) }
    }
    #[doc = "Peripheral Access Control Register."]
    #[inline(always)]
    pub const fn pacrp(self) -> crate::common::Reg<regs::Pacrp, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x6cusize) as _) }
    }
}
pub mod regs;
