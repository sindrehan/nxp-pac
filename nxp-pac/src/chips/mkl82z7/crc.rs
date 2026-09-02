#[doc = "Cyclic Redundancy Check."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Crc {
    ptr: *mut u8,
}
unsafe impl Send for Crc {}
unsafe impl Sync for Crc {}
impl Crc {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "CRC_CRCL register."]
    #[inline(always)]
    pub const fn crcl(self) -> crate::common::Reg<regs::Crcl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "CRC_CRCLL register."]
    #[inline(always)]
    pub const fn crcll(self) -> crate::common::Reg<regs::Crcll, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "CRC Data register."]
    #[inline(always)]
    pub const fn data(self) -> crate::common::Reg<regs::Data, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "CRC_CRCLU register."]
    #[inline(always)]
    pub const fn crclu(self) -> crate::common::Reg<regs::Crclu, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01usize) as _) }
    }
    #[doc = "CRC_CRCH register."]
    #[inline(always)]
    pub const fn crch(self) -> crate::common::Reg<regs::Crch, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02usize) as _) }
    }
    #[doc = "CRC_CRCHL register."]
    #[inline(always)]
    pub const fn crchl(self) -> crate::common::Reg<regs::Crchl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02usize) as _) }
    }
    #[doc = "CRC_CRCHU register."]
    #[inline(always)]
    pub const fn crchu(self) -> crate::common::Reg<regs::Crchu, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x03usize) as _) }
    }
    #[doc = "CRC Polynomial register."]
    #[inline(always)]
    pub const fn gpoly(self) -> crate::common::Reg<regs::Gpoly, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "CRC_GPOLYL register."]
    #[inline(always)]
    pub const fn gpolyl(self) -> crate::common::Reg<regs::Gpolyl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "CRC_GPOLYLL register."]
    #[inline(always)]
    pub const fn gpolyll(self) -> crate::common::Reg<regs::Gpolyll, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "CRC_GPOLYLU register."]
    #[inline(always)]
    pub const fn gpolylu(self) -> crate::common::Reg<regs::Gpolylu, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x05usize) as _) }
    }
    #[doc = "CRC_GPOLYH register."]
    #[inline(always)]
    pub const fn gpolyh(self) -> crate::common::Reg<regs::Gpolyh, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x06usize) as _) }
    }
    #[doc = "CRC_GPOLYHL register."]
    #[inline(always)]
    pub const fn gpolyhl(self) -> crate::common::Reg<regs::Gpolyhl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x06usize) as _) }
    }
    #[doc = "CRC_GPOLYHU register."]
    #[inline(always)]
    pub const fn gpolyhu(self) -> crate::common::Reg<regs::Gpolyhu, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x07usize) as _) }
    }
    #[doc = "CRC Control register."]
    #[inline(always)]
    pub const fn ctrl(self) -> crate::common::Reg<regs::Ctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "CRC_CTRLHU register."]
    #[inline(always)]
    pub const fn ctrlhu(self) -> crate::common::Reg<regs::Ctrlhu, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0busize) as _) }
    }
}
pub mod regs;
pub mod vals;
