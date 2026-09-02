#[doc = "Generation 2008 Watchdog Timer."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Wdog {
    ptr: *mut u8,
}
unsafe impl Send for Wdog {}
unsafe impl Sync for Wdog {}
impl Wdog {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Watchdog Status and Control Register High."]
    #[inline(always)]
    pub const fn stctrlh(self) -> crate::common::Reg<regs::Stctrlh, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "Watchdog Status and Control Register Low."]
    #[inline(always)]
    pub const fn stctrll(self) -> crate::common::Reg<regs::Stctrll, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02usize) as _) }
    }
    #[doc = "Watchdog Time-out Value Register High."]
    #[inline(always)]
    pub const fn tovalh(self) -> crate::common::Reg<regs::Tovalh, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "Watchdog Time-out Value Register Low."]
    #[inline(always)]
    pub const fn tovall(self) -> crate::common::Reg<regs::Tovall, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x06usize) as _) }
    }
    #[doc = "Watchdog Window Register High."]
    #[inline(always)]
    pub const fn winh(self) -> crate::common::Reg<regs::Winh, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "Watchdog Window Register Low."]
    #[inline(always)]
    pub const fn winl(self) -> crate::common::Reg<regs::Winl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ausize) as _) }
    }
    #[doc = "Watchdog Refresh register."]
    #[inline(always)]
    pub const fn refresh(self) -> crate::common::Reg<regs::Refresh, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "Watchdog Unlock register."]
    #[inline(always)]
    pub const fn unlock(self) -> crate::common::Reg<regs::Unlock, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0eusize) as _) }
    }
    #[doc = "Watchdog Timer Output Register High."]
    #[inline(always)]
    pub const fn tmrouth(self) -> crate::common::Reg<regs::Tmrouth, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "Watchdog Timer Output Register Low."]
    #[inline(always)]
    pub const fn tmroutl(self) -> crate::common::Reg<regs::Tmroutl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x12usize) as _) }
    }
    #[doc = "Watchdog Reset Count register."]
    #[inline(always)]
    pub const fn rstcnt(self) -> crate::common::Reg<regs::Rstcnt, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "Watchdog Prescaler register."]
    #[inline(always)]
    pub const fn presc(self) -> crate::common::Reg<regs::Presc, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x16usize) as _) }
    }
}
pub mod regs;
pub mod vals;
