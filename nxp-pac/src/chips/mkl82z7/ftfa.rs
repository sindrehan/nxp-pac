#[doc = "Flash Memory Interface."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ftfa {
    ptr: *mut u8,
}
unsafe impl Send for Ftfa {}
unsafe impl Sync for Ftfa {}
impl Ftfa {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Flash Status Register."]
    #[inline(always)]
    pub const fn fstat(self) -> crate::common::Reg<regs::Fstat, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "Flash Configuration Register."]
    #[inline(always)]
    pub const fn fcnfg(self) -> crate::common::Reg<regs::Fcnfg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01usize) as _) }
    }
    #[doc = "Flash Security Register."]
    #[inline(always)]
    pub const fn fsec(self) -> crate::common::Reg<regs::Fsec, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02usize) as _) }
    }
    #[doc = "Flash Option Register."]
    #[inline(always)]
    pub const fn fopt(self) -> crate::common::Reg<regs::Fopt, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x03usize) as _) }
    }
    #[doc = "Flash Common Command Object Registers."]
    #[inline(always)]
    pub const fn fccob(self, n: usize) -> crate::common::Reg<regs::Fccob, crate::common::RW> {
        assert!(n < 12usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize + n * 1usize) as _) }
    }
    #[doc = "Program Flash Protection Registers."]
    #[inline(always)]
    pub const fn fprot(self, n: usize) -> crate::common::Reg<regs::Fprot, crate::common::RW> {
        assert!(n < 4usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize + n * 1usize) as _) }
    }
    #[doc = "Execute-only Access Registers."]
    #[inline(always)]
    pub const fn xacc(self, n: usize) -> crate::common::Reg<regs::Xacc, crate::common::R> {
        assert!(n < 8usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x18usize + n * 1usize) as _) }
    }
    #[doc = "Supervisor-only Access Registers."]
    #[inline(always)]
    pub const fn sacc(self, n: usize) -> crate::common::Reg<regs::Sacc, crate::common::R> {
        assert!(n < 8usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize + n * 1usize) as _) }
    }
    #[doc = "Flash Access Segment Size Register."]
    #[inline(always)]
    pub const fn facss(self) -> crate::common::Reg<regs::Facss, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x28usize) as _) }
    }
    #[doc = "Flash Access Segment Number Register."]
    #[inline(always)]
    pub const fn facsn(self) -> crate::common::Reg<regs::Facsn, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2busize) as _) }
    }
}
pub mod regs;
pub mod vals;
