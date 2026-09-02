#[doc = "Multipurpose Clock Generator module."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Mcg {
    ptr: *mut u8,
}
unsafe impl Send for Mcg {}
unsafe impl Sync for Mcg {}
impl Mcg {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "MCG Control 1 Register."]
    #[inline(always)]
    pub const fn c1(self) -> crate::common::Reg<regs::C1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "MCG Control 2 Register."]
    #[inline(always)]
    pub const fn c2(self) -> crate::common::Reg<regs::C2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01usize) as _) }
    }
    #[doc = "MCG Control 3 Register."]
    #[inline(always)]
    pub const fn c3(self) -> crate::common::Reg<regs::C3, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02usize) as _) }
    }
    #[doc = "MCG Control 4 Register."]
    #[inline(always)]
    pub const fn c4(self) -> crate::common::Reg<regs::C4, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x03usize) as _) }
    }
    #[doc = "MCG Control 5 Register."]
    #[inline(always)]
    pub const fn c5(self) -> crate::common::Reg<regs::C5, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "MCG Control 6 Register."]
    #[inline(always)]
    pub const fn c6(self) -> crate::common::Reg<regs::C6, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x05usize) as _) }
    }
    #[doc = "MCG Status Register."]
    #[inline(always)]
    pub const fn s(self) -> crate::common::Reg<regs::S, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x06usize) as _) }
    }
    #[doc = "MCG Status and Control Register."]
    #[inline(always)]
    pub const fn sc(self) -> crate::common::Reg<regs::Sc, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "MCG Auto Trim Compare Value High Register."]
    #[inline(always)]
    pub const fn atcvh(self) -> crate::common::Reg<regs::Atcvh, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ausize) as _) }
    }
    #[doc = "MCG Auto Trim Compare Value Low Register."]
    #[inline(always)]
    pub const fn atcvl(self) -> crate::common::Reg<regs::Atcvl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0busize) as _) }
    }
    #[doc = "MCG Control 7 Register."]
    #[inline(always)]
    pub const fn c7(self) -> crate::common::Reg<regs::C7, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "MCG Control 8 Register."]
    #[inline(always)]
    pub const fn c8(self) -> crate::common::Reg<regs::C8, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0dusize) as _) }
    }
}
pub mod regs;
pub mod vals;
