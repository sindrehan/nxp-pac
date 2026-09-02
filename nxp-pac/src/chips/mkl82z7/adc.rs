#[doc = "Analog-to-Digital Converter."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Adc {
    ptr: *mut u8,
}
unsafe impl Send for Adc {}
unsafe impl Sync for Adc {}
impl Adc {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "ADC Status and Control Registers 1."]
    #[inline(always)]
    pub const fn sc1(self, n: usize) -> crate::common::Reg<regs::Sc1, crate::common::RW> {
        assert!(n < 2usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize + n * 4usize) as _) }
    }
    #[doc = "ADC Configuration Register 1."]
    #[inline(always)]
    pub const fn cfg1(self) -> crate::common::Reg<regs::Cfg1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "ADC Configuration Register 2."]
    #[inline(always)]
    pub const fn cfg2(self) -> crate::common::Reg<regs::Cfg2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "ADC Data Result Register."]
    #[inline(always)]
    pub const fn r(self, n: usize) -> crate::common::Reg<regs::R, crate::common::R> {
        assert!(n < 2usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize + n * 4usize) as _) }
    }
    #[doc = "Compare Value Registers."]
    #[inline(always)]
    pub const fn cv(self, n: usize) -> crate::common::Reg<regs::Cv, crate::common::RW> {
        assert!(n < 2usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x18usize + n * 4usize) as _) }
    }
    #[doc = "Status and Control Register 2."]
    #[inline(always)]
    pub const fn sc2(self) -> crate::common::Reg<regs::Sc2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize) as _) }
    }
    #[doc = "Status and Control Register 3."]
    #[inline(always)]
    pub const fn sc3(self) -> crate::common::Reg<regs::Sc3, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x24usize) as _) }
    }
    #[doc = "ADC Offset Correction Register."]
    #[inline(always)]
    pub const fn ofs(self) -> crate::common::Reg<regs::Ofs, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x28usize) as _) }
    }
    #[doc = "ADC Plus-Side Gain Register."]
    #[inline(always)]
    pub const fn pg(self) -> crate::common::Reg<regs::Pg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2cusize) as _) }
    }
    #[doc = "ADC Minus-Side Gain Register."]
    #[inline(always)]
    pub const fn mg(self) -> crate::common::Reg<regs::Mg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x30usize) as _) }
    }
    #[doc = "ADC Plus-Side General Calibration Value Register."]
    #[inline(always)]
    pub const fn clpd(self) -> crate::common::Reg<regs::Clpd, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x34usize) as _) }
    }
    #[doc = "ADC Plus-Side General Calibration Value Register."]
    #[inline(always)]
    pub const fn clps(self) -> crate::common::Reg<regs::Clps, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x38usize) as _) }
    }
    #[doc = "ADC Plus-Side General Calibration Value Register."]
    #[inline(always)]
    pub const fn clp4(self) -> crate::common::Reg<regs::Clp4, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3cusize) as _) }
    }
    #[doc = "ADC Plus-Side General Calibration Value Register."]
    #[inline(always)]
    pub const fn clp3(self) -> crate::common::Reg<regs::Clp3, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x40usize) as _) }
    }
    #[doc = "ADC Plus-Side General Calibration Value Register."]
    #[inline(always)]
    pub const fn clp2(self) -> crate::common::Reg<regs::Clp2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x44usize) as _) }
    }
    #[doc = "ADC Plus-Side General Calibration Value Register."]
    #[inline(always)]
    pub const fn clp1(self) -> crate::common::Reg<regs::Clp1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x48usize) as _) }
    }
    #[doc = "ADC Plus-Side General Calibration Value Register."]
    #[inline(always)]
    pub const fn clp0(self) -> crate::common::Reg<regs::Clp0, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x4cusize) as _) }
    }
    #[doc = "ADC Minus-Side General Calibration Value Register."]
    #[inline(always)]
    pub const fn clmd(self) -> crate::common::Reg<regs::Clmd, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x54usize) as _) }
    }
    #[doc = "ADC Minus-Side General Calibration Value Register."]
    #[inline(always)]
    pub const fn clms(self) -> crate::common::Reg<regs::Clms, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x58usize) as _) }
    }
    #[doc = "ADC Minus-Side General Calibration Value Register."]
    #[inline(always)]
    pub const fn clm4(self) -> crate::common::Reg<regs::Clm4, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x5cusize) as _) }
    }
    #[doc = "ADC Minus-Side General Calibration Value Register."]
    #[inline(always)]
    pub const fn clm3(self) -> crate::common::Reg<regs::Clm3, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x60usize) as _) }
    }
    #[doc = "ADC Minus-Side General Calibration Value Register."]
    #[inline(always)]
    pub const fn clm2(self) -> crate::common::Reg<regs::Clm2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x64usize) as _) }
    }
    #[doc = "ADC Minus-Side General Calibration Value Register."]
    #[inline(always)]
    pub const fn clm1(self) -> crate::common::Reg<regs::Clm1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x68usize) as _) }
    }
    #[doc = "ADC Minus-Side General Calibration Value Register."]
    #[inline(always)]
    pub const fn clm0(self) -> crate::common::Reg<regs::Clm0, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x6cusize) as _) }
    }
}
pub mod regs;
pub mod vals;
