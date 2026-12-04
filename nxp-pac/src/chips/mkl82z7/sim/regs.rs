#[doc = "System Clock Divider Register 1."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Clkdiv1(pub u32);
impl Clkdiv1 {
    #[doc = "Clock 5 output divider value."]
    #[must_use]
    #[inline(always)]
    pub const fn outdiv5(&self) -> super::vals::Outdiv5 {
        let val = (self.0 >> 12usize) & 0x0f;
        super::vals::Outdiv5::from_bits(val as u8)
    }
    #[doc = "Clock 5 output divider value."]
    #[inline(always)]
    pub const fn set_outdiv5(&mut self, val: super::vals::Outdiv5) {
        self.0 = (self.0 & !(0x0f << 12usize)) | (((val.to_bits() as u32) & 0x0f) << 12usize);
    }
    #[doc = "Clock 4 output divider value."]
    #[must_use]
    #[inline(always)]
    pub const fn outdiv4(&self) -> super::vals::Outdiv4 {
        let val = (self.0 >> 16usize) & 0x0f;
        super::vals::Outdiv4::from_bits(val as u8)
    }
    #[doc = "Clock 4 output divider value."]
    #[inline(always)]
    pub const fn set_outdiv4(&mut self, val: super::vals::Outdiv4) {
        self.0 = (self.0 & !(0x0f << 16usize)) | (((val.to_bits() as u32) & 0x0f) << 16usize);
    }
    #[doc = "Clock 2 output divider value."]
    #[must_use]
    #[inline(always)]
    pub const fn outdiv2(&self) -> super::vals::Outdiv2 {
        let val = (self.0 >> 24usize) & 0x0f;
        super::vals::Outdiv2::from_bits(val as u8)
    }
    #[doc = "Clock 2 output divider value."]
    #[inline(always)]
    pub const fn set_outdiv2(&mut self, val: super::vals::Outdiv2) {
        self.0 = (self.0 & !(0x0f << 24usize)) | (((val.to_bits() as u32) & 0x0f) << 24usize);
    }
    #[doc = "Clock 1 output divider value."]
    #[must_use]
    #[inline(always)]
    pub const fn outdiv1(&self) -> super::vals::Outdiv1 {
        let val = (self.0 >> 28usize) & 0x0f;
        super::vals::Outdiv1::from_bits(val as u8)
    }
    #[doc = "Clock 1 output divider value."]
    #[inline(always)]
    pub const fn set_outdiv1(&mut self, val: super::vals::Outdiv1) {
        self.0 = (self.0 & !(0x0f << 28usize)) | (((val.to_bits() as u32) & 0x0f) << 28usize);
    }
}
impl Default for Clkdiv1 {
    #[inline(always)]
    fn default() -> Clkdiv1 {
        Clkdiv1(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Clkdiv1 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Clkdiv1")
            .field("outdiv5", &self.outdiv5())
            .field("outdiv4", &self.outdiv4())
            .field("outdiv2", &self.outdiv2())
            .field("outdiv1", &self.outdiv1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Clkdiv1 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Clkdiv1 {{ outdiv5: {:?}, outdiv4: {:?}, outdiv2: {:?}, outdiv1: {:?} }}",
            self.outdiv5(),
            self.outdiv4(),
            self.outdiv2(),
            self.outdiv1()
        )
    }
}
#[doc = "System Clock Divider Register 2."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Clkdiv2(pub u32);
impl Clkdiv2 {
    #[doc = "USB clock divider fraction."]
    #[must_use]
    #[inline(always)]
    pub const fn usbfrac(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "USB clock divider fraction."]
    #[inline(always)]
    pub const fn set_usbfrac(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "USB clock divider divisor."]
    #[must_use]
    #[inline(always)]
    pub const fn usbdiv(&self) -> u8 {
        let val = (self.0 >> 1usize) & 0x07;
        val as u8
    }
    #[doc = "USB clock divider divisor."]
    #[inline(always)]
    pub const fn set_usbdiv(&mut self, val: u8) {
        self.0 = (self.0 & !(0x07 << 1usize)) | (((val as u32) & 0x07) << 1usize);
    }
}
impl Default for Clkdiv2 {
    #[inline(always)]
    fn default() -> Clkdiv2 {
        Clkdiv2(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Clkdiv2 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Clkdiv2")
            .field("usbfrac", &self.usbfrac())
            .field("usbdiv", &self.usbdiv())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Clkdiv2 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Clkdiv2 {{ usbfrac: {=bool:?}, usbdiv: {=u8:?} }}",
            self.usbfrac(),
            self.usbdiv()
        )
    }
}
#[doc = "System Clock Divider Register 3."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Clkdiv3(pub u32);
impl Clkdiv3 {
    #[doc = "PLLFLL clock divider fraction."]
    #[must_use]
    #[inline(always)]
    pub const fn pllfllfrac(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "PLLFLL clock divider fraction."]
    #[inline(always)]
    pub const fn set_pllfllfrac(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "PLLFLL clock divider divisor."]
    #[must_use]
    #[inline(always)]
    pub const fn pllflldiv(&self) -> u8 {
        let val = (self.0 >> 1usize) & 0x07;
        val as u8
    }
    #[doc = "PLLFLL clock divider divisor."]
    #[inline(always)]
    pub const fn set_pllflldiv(&mut self, val: u8) {
        self.0 = (self.0 & !(0x07 << 1usize)) | (((val as u32) & 0x07) << 1usize);
    }
}
impl Default for Clkdiv3 {
    #[inline(always)]
    fn default() -> Clkdiv3 {
        Clkdiv3(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Clkdiv3 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Clkdiv3")
            .field("pllfllfrac", &self.pllfllfrac())
            .field("pllflldiv", &self.pllflldiv())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Clkdiv3 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Clkdiv3 {{ pllfllfrac: {=bool:?}, pllflldiv: {=u8:?} }}",
            self.pllfllfrac(),
            self.pllflldiv()
        )
    }
}
#[doc = "Flash Configuration Register 1."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fcfg1(pub u32);
impl Fcfg1 {
    #[doc = "Flash Disable."]
    #[must_use]
    #[inline(always)]
    pub const fn flashdis(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Flash Disable."]
    #[inline(always)]
    pub const fn set_flashdis(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Flash Doze."]
    #[must_use]
    #[inline(always)]
    pub const fn flashdoze(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Flash Doze."]
    #[inline(always)]
    pub const fn set_flashdoze(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Program flash size."]
    #[must_use]
    #[inline(always)]
    pub const fn pfsize(&self) -> super::vals::Pfsize {
        let val = (self.0 >> 24usize) & 0x0f;
        super::vals::Pfsize::from_bits(val as u8)
    }
    #[doc = "Program flash size."]
    #[inline(always)]
    pub const fn set_pfsize(&mut self, val: super::vals::Pfsize) {
        self.0 = (self.0 & !(0x0f << 24usize)) | (((val.to_bits() as u32) & 0x0f) << 24usize);
    }
}
impl Default for Fcfg1 {
    #[inline(always)]
    fn default() -> Fcfg1 {
        Fcfg1(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Fcfg1 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Fcfg1")
            .field("flashdis", &self.flashdis())
            .field("flashdoze", &self.flashdoze())
            .field("pfsize", &self.pfsize())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Fcfg1 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Fcfg1 {{ flashdis: {=bool:?}, flashdoze: {=bool:?}, pfsize: {:?} }}",
            self.flashdis(),
            self.flashdoze(),
            self.pfsize()
        )
    }
}
#[doc = "Flash Configuration Register 2."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fcfg2(pub u32);
impl Fcfg2 {
    #[doc = "Max address block 0."]
    #[must_use]
    #[inline(always)]
    pub const fn maxaddr0(&self) -> u8 {
        let val = (self.0 >> 24usize) & 0x7f;
        val as u8
    }
    #[doc = "Max address block 0."]
    #[inline(always)]
    pub const fn set_maxaddr0(&mut self, val: u8) {
        self.0 = (self.0 & !(0x7f << 24usize)) | (((val as u32) & 0x7f) << 24usize);
    }
}
impl Default for Fcfg2 {
    #[inline(always)]
    fn default() -> Fcfg2 {
        Fcfg2(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Fcfg2 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Fcfg2")
            .field("maxaddr0", &self.maxaddr0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Fcfg2 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Fcfg2 {{ maxaddr0: {=u8:?} }}", self.maxaddr0())
    }
}
#[doc = "Misc Control Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Miscctrl(pub u32);
impl Miscctrl {
    #[doc = "DMA Channel Interrupts Select 0."]
    #[must_use]
    #[inline(always)]
    pub const fn dmaintsel0(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "DMA Channel Interrupts Select 0."]
    #[inline(always)]
    pub const fn set_dmaintsel0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "DMA Channel Interrupts Select 1."]
    #[must_use]
    #[inline(always)]
    pub const fn dmaintsel1(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "DMA Channel Interrupts Select 1."]
    #[inline(always)]
    pub const fn set_dmaintsel1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "DMA Channel Interrupts Select 2."]
    #[must_use]
    #[inline(always)]
    pub const fn dmaintsel2(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "DMA Channel Interrupts Select 2."]
    #[inline(always)]
    pub const fn set_dmaintsel2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "DMA Channel Interrupts Select 3."]
    #[must_use]
    #[inline(always)]
    pub const fn dmaintsel3(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "DMA Channel Interrupts Select 3."]
    #[inline(always)]
    pub const fn set_dmaintsel3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "LTC Status."]
    #[must_use]
    #[inline(always)]
    pub const fn ltcen(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "LTC Status."]
    #[inline(always)]
    pub const fn set_ltcen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
}
impl Default for Miscctrl {
    #[inline(always)]
    fn default() -> Miscctrl {
        Miscctrl(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Miscctrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Miscctrl")
            .field("dmaintsel0", &self.dmaintsel0())
            .field("dmaintsel1", &self.dmaintsel1())
            .field("dmaintsel2", &self.dmaintsel2())
            .field("dmaintsel3", &self.dmaintsel3())
            .field("ltcen", &self.ltcen())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Miscctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Miscctrl {{ dmaintsel0: {=bool:?}, dmaintsel1: {=bool:?}, dmaintsel2: {=bool:?}, dmaintsel3: {=bool:?}, ltcen: {=bool:?} }}",
            self.dmaintsel0(),
            self.dmaintsel1(),
            self.dmaintsel2(),
            self.dmaintsel3(),
            self.ltcen()
        )
    }
}
#[doc = "System Clock Gating Control Register 4."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Scgc4(pub u32);
impl Scgc4 {
    #[doc = "EWM Clock Gate Control."]
    #[must_use]
    #[inline(always)]
    pub const fn ewm(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "EWM Clock Gate Control."]
    #[inline(always)]
    pub const fn set_ewm(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "I2C0 Clock Gate Control."]
    #[must_use]
    #[inline(always)]
    pub const fn i2c0(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "I2C0 Clock Gate Control."]
    #[inline(always)]
    pub const fn set_i2c0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "I2C1 Clock Gate Control."]
    #[must_use]
    #[inline(always)]
    pub const fn i2c1(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "I2C1 Clock Gate Control."]
    #[inline(always)]
    pub const fn set_i2c1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
    #[doc = "USB_OTG Clock Gate Control."]
    #[must_use]
    #[inline(always)]
    pub const fn usbotg(&self) -> bool {
        let val = (self.0 >> 18usize) & 0x01;
        val != 0
    }
    #[doc = "USB_OTG Clock Gate Control."]
    #[inline(always)]
    pub const fn set_usbotg(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
    }
    #[doc = "CMP Clock Gate Control."]
    #[must_use]
    #[inline(always)]
    pub const fn cmp(&self) -> bool {
        let val = (self.0 >> 19usize) & 0x01;
        val != 0
    }
    #[doc = "CMP Clock Gate Control."]
    #[inline(always)]
    pub const fn set_cmp(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
    }
    #[doc = "VREF Clock Gate Control."]
    #[must_use]
    #[inline(always)]
    pub const fn vref(&self) -> bool {
        let val = (self.0 >> 20usize) & 0x01;
        val != 0
    }
    #[doc = "VREF Clock Gate Control."]
    #[inline(always)]
    pub const fn set_vref(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
    }
}
impl Default for Scgc4 {
    #[inline(always)]
    fn default() -> Scgc4 {
        Scgc4(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Scgc4 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Scgc4")
            .field("ewm", &self.ewm())
            .field("i2c0", &self.i2c0())
            .field("i2c1", &self.i2c1())
            .field("usbotg", &self.usbotg())
            .field("cmp", &self.cmp())
            .field("vref", &self.vref())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Scgc4 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Scgc4 {{ ewm: {=bool:?}, i2c0: {=bool:?}, i2c1: {=bool:?}, usbotg: {=bool:?}, cmp: {=bool:?}, vref: {=bool:?} }}",
            self.ewm(),
            self.i2c0(),
            self.i2c1(),
            self.usbotg(),
            self.cmp(),
            self.vref()
        )
    }
}
#[doc = "System Clock Gating Control Register 5."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Scgc5(pub u32);
impl Scgc5 {
    #[doc = "LPTMR0 Clock Gate Control."]
    #[must_use]
    #[inline(always)]
    pub const fn lptmr0(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "LPTMR0 Clock Gate Control."]
    #[inline(always)]
    pub const fn set_lptmr0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "SECREG Clock Gate Control."]
    #[must_use]
    #[inline(always)]
    pub const fn secreg(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "SECREG Clock Gate Control."]
    #[inline(always)]
    pub const fn set_secreg(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "LPTMR1 Clock Gate Control."]
    #[must_use]
    #[inline(always)]
    pub const fn lptmr1(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "LPTMR1 Clock Gate Control."]
    #[inline(always)]
    pub const fn set_lptmr1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "TSI Access Control."]
    #[must_use]
    #[inline(always)]
    pub const fn tsi(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "TSI Access Control."]
    #[inline(always)]
    pub const fn set_tsi(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "PTA Clock Gate Control."]
    #[must_use]
    #[inline(always)]
    pub const fn pta(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "PTA Clock Gate Control."]
    #[inline(always)]
    pub const fn set_pta(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
    #[doc = "PTB Clock Gate Control."]
    #[must_use]
    #[inline(always)]
    pub const fn ptb(&self) -> bool {
        let val = (self.0 >> 10usize) & 0x01;
        val != 0
    }
    #[doc = "PTB Clock Gate Control."]
    #[inline(always)]
    pub const fn set_ptb(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
    }
    #[doc = "PTC Clock Gate Control."]
    #[must_use]
    #[inline(always)]
    pub const fn ptc(&self) -> bool {
        let val = (self.0 >> 11usize) & 0x01;
        val != 0
    }
    #[doc = "PTC Clock Gate Control."]
    #[inline(always)]
    pub const fn set_ptc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
    }
    #[doc = "PTD Clock Gate Control."]
    #[must_use]
    #[inline(always)]
    pub const fn ptd(&self) -> bool {
        let val = (self.0 >> 12usize) & 0x01;
        val != 0
    }
    #[doc = "PTD Clock Gate Control."]
    #[inline(always)]
    pub const fn set_ptd(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
    }
    #[doc = "PTE Clock Gate Control."]
    #[must_use]
    #[inline(always)]
    pub const fn pte(&self) -> bool {
        let val = (self.0 >> 13usize) & 0x01;
        val != 0
    }
    #[doc = "PTE Clock Gate Control."]
    #[inline(always)]
    pub const fn set_pte(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
    }
    #[doc = "EMVSIM0 Clock Gate Control."]
    #[must_use]
    #[inline(always)]
    pub const fn emvsim0(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "EMVSIM0 Clock Gate Control."]
    #[inline(always)]
    pub const fn set_emvsim0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "EMVSIM1 Clock Gate Control."]
    #[must_use]
    #[inline(always)]
    pub const fn emvsim1(&self) -> bool {
        let val = (self.0 >> 15usize) & 0x01;
        val != 0
    }
    #[doc = "EMVSIM1 Clock Gate Control."]
    #[inline(always)]
    pub const fn set_emvsim1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
    }
    #[doc = "LTC Clock Gate Control."]
    #[must_use]
    #[inline(always)]
    pub const fn ltc(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "LTC Clock Gate Control."]
    #[inline(always)]
    pub const fn set_ltc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
    #[doc = "LPUART0 Clock Gate Control."]
    #[must_use]
    #[inline(always)]
    pub const fn lpuart0(&self) -> bool {
        let val = (self.0 >> 20usize) & 0x01;
        val != 0
    }
    #[doc = "LPUART0 Clock Gate Control."]
    #[inline(always)]
    pub const fn set_lpuart0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
    }
    #[doc = "LPUART1 Clock Gate Control."]
    #[must_use]
    #[inline(always)]
    pub const fn lpuart1(&self) -> bool {
        let val = (self.0 >> 21usize) & 0x01;
        val != 0
    }
    #[doc = "LPUART1 Clock Gate Control."]
    #[inline(always)]
    pub const fn set_lpuart1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
    }
    #[doc = "LPUART2 Clock Gate Control."]
    #[must_use]
    #[inline(always)]
    pub const fn lpuart2(&self) -> bool {
        let val = (self.0 >> 22usize) & 0x01;
        val != 0
    }
    #[doc = "LPUART2 Clock Gate Control."]
    #[inline(always)]
    pub const fn set_lpuart2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
    }
    #[doc = "QSPI0 Clock Gate Control."]
    #[must_use]
    #[inline(always)]
    pub const fn qspi0(&self) -> bool {
        let val = (self.0 >> 26usize) & 0x01;
        val != 0
    }
    #[doc = "QSPI0 Clock Gate Control."]
    #[inline(always)]
    pub const fn set_qspi0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
    }
    #[doc = "FLEXIO0 Clock Gate Control."]
    #[must_use]
    #[inline(always)]
    pub const fn flexio0(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "FLEXIO0 Clock Gate Control."]
    #[inline(always)]
    pub const fn set_flexio0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for Scgc5 {
    #[inline(always)]
    fn default() -> Scgc5 {
        Scgc5(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Scgc5 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Scgc5")
            .field("lptmr0", &self.lptmr0())
            .field("secreg", &self.secreg())
            .field("lptmr1", &self.lptmr1())
            .field("tsi", &self.tsi())
            .field("pta", &self.pta())
            .field("ptb", &self.ptb())
            .field("ptc", &self.ptc())
            .field("ptd", &self.ptd())
            .field("pte", &self.pte())
            .field("emvsim0", &self.emvsim0())
            .field("emvsim1", &self.emvsim1())
            .field("ltc", &self.ltc())
            .field("lpuart0", &self.lpuart0())
            .field("lpuart1", &self.lpuart1())
            .field("lpuart2", &self.lpuart2())
            .field("qspi0", &self.qspi0())
            .field("flexio0", &self.flexio0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Scgc5 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Scgc5 {{ lptmr0: {=bool:?}, secreg: {=bool:?}, lptmr1: {=bool:?}, tsi: {=bool:?}, pta: {=bool:?}, ptb: {=bool:?}, ptc: {=bool:?}, ptd: {=bool:?}, pte: {=bool:?}, emvsim0: {=bool:?}, emvsim1: {=bool:?}, ltc: {=bool:?}, lpuart0: {=bool:?}, lpuart1: {=bool:?}, lpuart2: {=bool:?}, qspi0: {=bool:?}, flexio0: {=bool:?} }}",
            self.lptmr0(),
            self.secreg(),
            self.lptmr1(),
            self.tsi(),
            self.pta(),
            self.ptb(),
            self.ptc(),
            self.ptd(),
            self.pte(),
            self.emvsim0(),
            self.emvsim1(),
            self.ltc(),
            self.lpuart0(),
            self.lpuart1(),
            self.lpuart2(),
            self.qspi0(),
            self.flexio0()
        )
    }
}
#[doc = "System Clock Gating Control Register 6."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Scgc6(pub u32);
impl Scgc6 {
    #[doc = "NVM Clock Gate Control."]
    #[must_use]
    #[inline(always)]
    pub const fn nvm(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "NVM Clock Gate Control."]
    #[inline(always)]
    pub const fn set_nvm(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "DMACHMUX Clock Gate Control."]
    #[must_use]
    #[inline(always)]
    pub const fn dmachmux(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "DMACHMUX Clock Gate Control."]
    #[inline(always)]
    pub const fn set_dmachmux(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "INTMUX0 Clock Gate Control."]
    #[must_use]
    #[inline(always)]
    pub const fn intmux0(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "INTMUX0 Clock Gate Control."]
    #[inline(always)]
    pub const fn set_intmux0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "TRNG Clock Gate Control."]
    #[must_use]
    #[inline(always)]
    pub const fn trng(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "TRNG Clock Gate Control."]
    #[inline(always)]
    pub const fn set_trng(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "SPI0 Clock Gate Control."]
    #[must_use]
    #[inline(always)]
    pub const fn spi0(&self) -> bool {
        let val = (self.0 >> 12usize) & 0x01;
        val != 0
    }
    #[doc = "SPI0 Clock Gate Control."]
    #[inline(always)]
    pub const fn set_spi0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
    }
    #[doc = "SPI1 Clock Gate Control."]
    #[must_use]
    #[inline(always)]
    pub const fn spi1(&self) -> bool {
        let val = (self.0 >> 13usize) & 0x01;
        val != 0
    }
    #[doc = "SPI1 Clock Gate Control."]
    #[inline(always)]
    pub const fn set_spi1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
    }
    #[doc = "CRC Clock Gate Control."]
    #[must_use]
    #[inline(always)]
    pub const fn crc(&self) -> bool {
        let val = (self.0 >> 18usize) & 0x01;
        val != 0
    }
    #[doc = "CRC Clock Gate Control."]
    #[inline(always)]
    pub const fn set_crc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
    }
    #[doc = "PIT0 Clock Gate Control."]
    #[must_use]
    #[inline(always)]
    pub const fn pit0(&self) -> bool {
        let val = (self.0 >> 23usize) & 0x01;
        val != 0
    }
    #[doc = "PIT0 Clock Gate Control."]
    #[inline(always)]
    pub const fn set_pit0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
    }
    #[doc = "TPM0 Clock Gate Control."]
    #[must_use]
    #[inline(always)]
    pub const fn tpm0(&self) -> bool {
        let val = (self.0 >> 24usize) & 0x01;
        val != 0
    }
    #[doc = "TPM0 Clock Gate Control."]
    #[inline(always)]
    pub const fn set_tpm0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
    }
    #[doc = "TPM1 Clock Gate Control."]
    #[must_use]
    #[inline(always)]
    pub const fn tpm1(&self) -> bool {
        let val = (self.0 >> 25usize) & 0x01;
        val != 0
    }
    #[doc = "TPM1 Clock Gate Control."]
    #[inline(always)]
    pub const fn set_tpm1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
    }
    #[doc = "TPM2 Clock Gate Control."]
    #[must_use]
    #[inline(always)]
    pub const fn tpm2(&self) -> bool {
        let val = (self.0 >> 26usize) & 0x01;
        val != 0
    }
    #[doc = "TPM2 Clock Gate Control."]
    #[inline(always)]
    pub const fn set_tpm2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
    }
    #[doc = "ADC0 Clock Gate Control."]
    #[must_use]
    #[inline(always)]
    pub const fn adc0(&self) -> bool {
        let val = (self.0 >> 27usize) & 0x01;
        val != 0
    }
    #[doc = "ADC0 Clock Gate Control."]
    #[inline(always)]
    pub const fn set_adc0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
    }
    #[doc = "RTC Clock Gate Control."]
    #[must_use]
    #[inline(always)]
    pub const fn rtc(&self) -> bool {
        let val = (self.0 >> 29usize) & 0x01;
        val != 0
    }
    #[doc = "RTC Clock Gate Control."]
    #[inline(always)]
    pub const fn set_rtc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
    }
    #[doc = "RTC_RF Clock Gate Control."]
    #[must_use]
    #[inline(always)]
    pub const fn rtc_rf(&self) -> bool {
        let val = (self.0 >> 30usize) & 0x01;
        val != 0
    }
    #[doc = "RTC_RF Clock Gate Control."]
    #[inline(always)]
    pub const fn set_rtc_rf(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
    }
    #[doc = "DAC0 Clock Gate Control."]
    #[must_use]
    #[inline(always)]
    pub const fn dac0(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "DAC0 Clock Gate Control."]
    #[inline(always)]
    pub const fn set_dac0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for Scgc6 {
    #[inline(always)]
    fn default() -> Scgc6 {
        Scgc6(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Scgc6 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Scgc6")
            .field("nvm", &self.nvm())
            .field("dmachmux", &self.dmachmux())
            .field("intmux0", &self.intmux0())
            .field("trng", &self.trng())
            .field("spi0", &self.spi0())
            .field("spi1", &self.spi1())
            .field("crc", &self.crc())
            .field("pit0", &self.pit0())
            .field("tpm0", &self.tpm0())
            .field("tpm1", &self.tpm1())
            .field("tpm2", &self.tpm2())
            .field("adc0", &self.adc0())
            .field("rtc", &self.rtc())
            .field("rtc_rf", &self.rtc_rf())
            .field("dac0", &self.dac0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Scgc6 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Scgc6 {{ nvm: {=bool:?}, dmachmux: {=bool:?}, intmux0: {=bool:?}, trng: {=bool:?}, spi0: {=bool:?}, spi1: {=bool:?}, crc: {=bool:?}, pit0: {=bool:?}, tpm0: {=bool:?}, tpm1: {=bool:?}, tpm2: {=bool:?}, adc0: {=bool:?}, rtc: {=bool:?}, rtc_rf: {=bool:?}, dac0: {=bool:?} }}",
            self.nvm(),
            self.dmachmux(),
            self.intmux0(),
            self.trng(),
            self.spi0(),
            self.spi1(),
            self.crc(),
            self.pit0(),
            self.tpm0(),
            self.tpm1(),
            self.tpm2(),
            self.adc0(),
            self.rtc(),
            self.rtc_rf(),
            self.dac0()
        )
    }
}
#[doc = "System Clock Gating Control Register 7."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Scgc7(pub u32);
impl Scgc7 {
    #[doc = "DMA Clock Gate Control."]
    #[must_use]
    #[inline(always)]
    pub const fn dma(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "DMA Clock Gate Control."]
    #[inline(always)]
    pub const fn set_dma(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "MPU Clock Gate Control."]
    #[must_use]
    #[inline(always)]
    pub const fn mpu(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "MPU Clock Gate Control."]
    #[inline(always)]
    pub const fn set_mpu(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
}
impl Default for Scgc7 {
    #[inline(always)]
    fn default() -> Scgc7 {
        Scgc7(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Scgc7 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Scgc7")
            .field("dma", &self.dma())
            .field("mpu", &self.mpu())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Scgc7 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Scgc7 {{ dma: {=bool:?}, mpu: {=bool:?} }}",
            self.dma(),
            self.mpu()
        )
    }
}
#[doc = "System Device Identification Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Sdid(pub u32);
impl Sdid {
    #[doc = "Pincount identification."]
    #[must_use]
    #[inline(always)]
    pub const fn pinid(&self) -> super::vals::Pinid {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pinid::from_bits(val as u8)
    }
    #[doc = "Pincount identification."]
    #[inline(always)]
    pub const fn set_pinid(&mut self, val: super::vals::Pinid) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Kinetis family ID."]
    #[must_use]
    #[inline(always)]
    pub const fn famid(&self) -> u8 {
        let val = (self.0 >> 4usize) & 0x07;
        val as u8
    }
    #[doc = "Kinetis family ID."]
    #[inline(always)]
    pub const fn set_famid(&mut self, val: u8) {
        self.0 = (self.0 & !(0x07 << 4usize)) | (((val as u32) & 0x07) << 4usize);
    }
    #[doc = "Device die number."]
    #[must_use]
    #[inline(always)]
    pub const fn dieid(&self) -> u8 {
        let val = (self.0 >> 7usize) & 0x1f;
        val as u8
    }
    #[doc = "Device die number."]
    #[inline(always)]
    pub const fn set_dieid(&mut self, val: u8) {
        self.0 = (self.0 & !(0x1f << 7usize)) | (((val as u32) & 0x1f) << 7usize);
    }
    #[doc = "Device Revision Number."]
    #[must_use]
    #[inline(always)]
    pub const fn revid(&self) -> u8 {
        let val = (self.0 >> 12usize) & 0x0f;
        val as u8
    }
    #[doc = "Device Revision Number."]
    #[inline(always)]
    pub const fn set_revid(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 12usize)) | (((val as u32) & 0x0f) << 12usize);
    }
    #[doc = "Kinetis Sub-Family ID."]
    #[must_use]
    #[inline(always)]
    pub const fn subfamid(&self) -> super::vals::Subfamid {
        let val = (self.0 >> 24usize) & 0x0f;
        super::vals::Subfamid::from_bits(val as u8)
    }
    #[doc = "Kinetis Sub-Family ID."]
    #[inline(always)]
    pub const fn set_subfamid(&mut self, val: super::vals::Subfamid) {
        self.0 = (self.0 & !(0x0f << 24usize)) | (((val.to_bits() as u32) & 0x0f) << 24usize);
    }
    #[doc = "Kinetis L family ID."]
    #[must_use]
    #[inline(always)]
    pub const fn familyid(&self) -> super::vals::Familyid {
        let val = (self.0 >> 28usize) & 0x0f;
        super::vals::Familyid::from_bits(val as u8)
    }
    #[doc = "Kinetis L family ID."]
    #[inline(always)]
    pub const fn set_familyid(&mut self, val: super::vals::Familyid) {
        self.0 = (self.0 & !(0x0f << 28usize)) | (((val.to_bits() as u32) & 0x0f) << 28usize);
    }
}
impl Default for Sdid {
    #[inline(always)]
    fn default() -> Sdid {
        Sdid(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Sdid {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Sdid")
            .field("pinid", &self.pinid())
            .field("famid", &self.famid())
            .field("dieid", &self.dieid())
            .field("revid", &self.revid())
            .field("subfamid", &self.subfamid())
            .field("familyid", &self.familyid())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Sdid {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Sdid {{ pinid: {:?}, famid: {=u8:?}, dieid: {=u8:?}, revid: {=u8:?}, subfamid: {:?}, familyid: {:?} }}",
            self.pinid(),
            self.famid(),
            self.dieid(),
            self.revid(),
            self.subfamid(),
            self.familyid()
        )
    }
}
#[doc = "Secure Key Register 0."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Seckey0(pub u32);
impl Seckey0 {
    #[doc = "Secure Key 31:0."]
    #[must_use]
    #[inline(always)]
    pub const fn seckey(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "Secure Key 31:0."]
    #[inline(always)]
    pub const fn set_seckey(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Seckey0 {
    #[inline(always)]
    fn default() -> Seckey0 {
        Seckey0(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Seckey0 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Seckey0")
            .field("seckey", &self.seckey())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Seckey0 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Seckey0 {{ seckey: {=u32:?} }}", self.seckey())
    }
}
#[doc = "Secure Key Register 1."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Seckey1(pub u32);
impl Seckey1 {
    #[doc = "Secure Key 31:0."]
    #[must_use]
    #[inline(always)]
    pub const fn seckey(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "Secure Key 31:0."]
    #[inline(always)]
    pub const fn set_seckey(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Seckey1 {
    #[inline(always)]
    fn default() -> Seckey1 {
        Seckey1(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Seckey1 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Seckey1")
            .field("seckey", &self.seckey())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Seckey1 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Seckey1 {{ seckey: {=u32:?} }}", self.seckey())
    }
}
#[doc = "Secure Key Register 2."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Seckey2(pub u32);
impl Seckey2 {
    #[doc = "Secure Key 31:0."]
    #[must_use]
    #[inline(always)]
    pub const fn seckey(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "Secure Key 31:0."]
    #[inline(always)]
    pub const fn set_seckey(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Seckey2 {
    #[inline(always)]
    fn default() -> Seckey2 {
        Seckey2(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Seckey2 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Seckey2")
            .field("seckey", &self.seckey())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Seckey2 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Seckey2 {{ seckey: {=u32:?} }}", self.seckey())
    }
}
#[doc = "Secure Key Register 3."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Seckey3(pub u32);
impl Seckey3 {
    #[doc = "Secure Key 31:0."]
    #[must_use]
    #[inline(always)]
    pub const fn seckey(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "Secure Key 31:0."]
    #[inline(always)]
    pub const fn set_seckey(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Seckey3 {
    #[inline(always)]
    fn default() -> Seckey3 {
        Seckey3(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Seckey3 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Seckey3")
            .field("seckey", &self.seckey())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Seckey3 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Seckey3 {{ seckey: {=u32:?} }}", self.seckey())
    }
}
#[doc = "System Options Register 1."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Sopt1(pub u32);
impl Sopt1 {
    #[doc = "System RAM Size."]
    #[must_use]
    #[inline(always)]
    pub const fn ramsize(&self) -> super::vals::Ramsize {
        let val = (self.0 >> 12usize) & 0x0f;
        super::vals::Ramsize::from_bits(val as u8)
    }
    #[doc = "System RAM Size."]
    #[inline(always)]
    pub const fn set_ramsize(&mut self, val: super::vals::Ramsize) {
        self.0 = (self.0 & !(0x0f << 12usize)) | (((val.to_bits() as u32) & 0x0f) << 12usize);
    }
    #[doc = "32K Oscillator Clock Select."]
    #[must_use]
    #[inline(always)]
    pub const fn osc32ksel(&self) -> super::vals::Osc32ksel {
        let val = (self.0 >> 18usize) & 0x03;
        super::vals::Osc32ksel::from_bits(val as u8)
    }
    #[doc = "32K Oscillator Clock Select."]
    #[inline(always)]
    pub const fn set_osc32ksel(&mut self, val: super::vals::Osc32ksel) {
        self.0 = (self.0 & !(0x03 << 18usize)) | (((val.to_bits() as u32) & 0x03) << 18usize);
    }
}
impl Default for Sopt1 {
    #[inline(always)]
    fn default() -> Sopt1 {
        Sopt1(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Sopt1 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Sopt1")
            .field("ramsize", &self.ramsize())
            .field("osc32ksel", &self.osc32ksel())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Sopt1 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Sopt1 {{ ramsize: {:?}, osc32ksel: {:?} }}",
            self.ramsize(),
            self.osc32ksel()
        )
    }
}
#[doc = "System Options Register 2."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Sopt2(pub u32);
impl Sopt2 {
    #[doc = "RTC clock out select."]
    #[must_use]
    #[inline(always)]
    pub const fn rtcclkouts(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "RTC clock out select."]
    #[inline(always)]
    pub const fn set_rtcclkouts(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "CLKOUT select."]
    #[must_use]
    #[inline(always)]
    pub const fn clkout(&self) -> super::vals::Clkout {
        let val = (self.0 >> 5usize) & 0x07;
        super::vals::Clkout::from_bits(val as u8)
    }
    #[doc = "CLKOUT select."]
    #[inline(always)]
    pub const fn set_clkout(&mut self, val: super::vals::Clkout) {
        self.0 = (self.0 & !(0x07 << 5usize)) | (((val.to_bits() as u32) & 0x07) << 5usize);
    }
    #[doc = "PLL/FLL clock select."]
    #[must_use]
    #[inline(always)]
    pub const fn pllfllsel(&self) -> super::vals::Pllfllsel {
        let val = (self.0 >> 16usize) & 0x03;
        super::vals::Pllfllsel::from_bits(val as u8)
    }
    #[doc = "PLL/FLL clock select."]
    #[inline(always)]
    pub const fn set_pllfllsel(&mut self, val: super::vals::Pllfllsel) {
        self.0 = (self.0 & !(0x03 << 16usize)) | (((val.to_bits() as u32) & 0x03) << 16usize);
    }
    #[doc = "USB clock source select."]
    #[must_use]
    #[inline(always)]
    pub const fn usbsrc(&self) -> bool {
        let val = (self.0 >> 18usize) & 0x01;
        val != 0
    }
    #[doc = "USB clock source select."]
    #[inline(always)]
    pub const fn set_usbsrc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
    }
    #[doc = "FlexIO Module Clock Source Select."]
    #[must_use]
    #[inline(always)]
    pub const fn flexiosrc(&self) -> super::vals::Flexiosrc {
        let val = (self.0 >> 22usize) & 0x03;
        super::vals::Flexiosrc::from_bits(val as u8)
    }
    #[doc = "FlexIO Module Clock Source Select."]
    #[inline(always)]
    pub const fn set_flexiosrc(&mut self, val: super::vals::Flexiosrc) {
        self.0 = (self.0 & !(0x03 << 22usize)) | (((val.to_bits() as u32) & 0x03) << 22usize);
    }
    #[doc = "TPM clock source select."]
    #[must_use]
    #[inline(always)]
    pub const fn tpmsrc(&self) -> super::vals::Tpmsrc {
        let val = (self.0 >> 24usize) & 0x03;
        super::vals::Tpmsrc::from_bits(val as u8)
    }
    #[doc = "TPM clock source select."]
    #[inline(always)]
    pub const fn set_tpmsrc(&mut self, val: super::vals::Tpmsrc) {
        self.0 = (self.0 & !(0x03 << 24usize)) | (((val.to_bits() as u32) & 0x03) << 24usize);
    }
    #[doc = "LPUART clock source select."]
    #[must_use]
    #[inline(always)]
    pub const fn lpuartsrc(&self) -> super::vals::Lpuartsrc {
        let val = (self.0 >> 26usize) & 0x03;
        super::vals::Lpuartsrc::from_bits(val as u8)
    }
    #[doc = "LPUART clock source select."]
    #[inline(always)]
    pub const fn set_lpuartsrc(&mut self, val: super::vals::Lpuartsrc) {
        self.0 = (self.0 & !(0x03 << 26usize)) | (((val.to_bits() as u32) & 0x03) << 26usize);
    }
    #[doc = "EMVSIM Module Clock Source Select."]
    #[must_use]
    #[inline(always)]
    pub const fn emvsimsrc(&self) -> super::vals::Emvsimsrc {
        let val = (self.0 >> 30usize) & 0x03;
        super::vals::Emvsimsrc::from_bits(val as u8)
    }
    #[doc = "EMVSIM Module Clock Source Select."]
    #[inline(always)]
    pub const fn set_emvsimsrc(&mut self, val: super::vals::Emvsimsrc) {
        self.0 = (self.0 & !(0x03 << 30usize)) | (((val.to_bits() as u32) & 0x03) << 30usize);
    }
}
impl Default for Sopt2 {
    #[inline(always)]
    fn default() -> Sopt2 {
        Sopt2(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Sopt2 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Sopt2")
            .field("rtcclkouts", &self.rtcclkouts())
            .field("clkout", &self.clkout())
            .field("pllfllsel", &self.pllfllsel())
            .field("usbsrc", &self.usbsrc())
            .field("flexiosrc", &self.flexiosrc())
            .field("tpmsrc", &self.tpmsrc())
            .field("lpuartsrc", &self.lpuartsrc())
            .field("emvsimsrc", &self.emvsimsrc())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Sopt2 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Sopt2 {{ rtcclkouts: {=bool:?}, clkout: {:?}, pllfllsel: {:?}, usbsrc: {=bool:?}, flexiosrc: {:?}, tpmsrc: {:?}, lpuartsrc: {:?}, emvsimsrc: {:?} }}",
            self.rtcclkouts(),
            self.clkout(),
            self.pllfllsel(),
            self.usbsrc(),
            self.flexiosrc(),
            self.tpmsrc(),
            self.lpuartsrc(),
            self.emvsimsrc()
        )
    }
}
#[doc = "System Options Register 5."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Sopt5(pub u32);
impl Sopt5 {
    #[doc = "LPUART0 transmit data source select."]
    #[must_use]
    #[inline(always)]
    pub const fn lpuart0txsrc(&self) -> super::vals::Lpuart0txsrc {
        let val = (self.0 >> 16usize) & 0x03;
        super::vals::Lpuart0txsrc::from_bits(val as u8)
    }
    #[doc = "LPUART0 transmit data source select."]
    #[inline(always)]
    pub const fn set_lpuart0txsrc(&mut self, val: super::vals::Lpuart0txsrc) {
        self.0 = (self.0 & !(0x03 << 16usize)) | (((val.to_bits() as u32) & 0x03) << 16usize);
    }
    #[doc = "LPUART 0 receive data source select."]
    #[must_use]
    #[inline(always)]
    pub const fn lpuart0rxsrc(&self) -> super::vals::Lpuart0rxsrc {
        let val = (self.0 >> 18usize) & 0x03;
        super::vals::Lpuart0rxsrc::from_bits(val as u8)
    }
    #[doc = "LPUART 0 receive data source select."]
    #[inline(always)]
    pub const fn set_lpuart0rxsrc(&mut self, val: super::vals::Lpuart0rxsrc) {
        self.0 = (self.0 & !(0x03 << 18usize)) | (((val.to_bits() as u32) & 0x03) << 18usize);
    }
    #[doc = "LPUART1 transmit data source select."]
    #[must_use]
    #[inline(always)]
    pub const fn lpuart1txsrc(&self) -> super::vals::Lpuart1txsrc {
        let val = (self.0 >> 20usize) & 0x03;
        super::vals::Lpuart1txsrc::from_bits(val as u8)
    }
    #[doc = "LPUART1 transmit data source select."]
    #[inline(always)]
    pub const fn set_lpuart1txsrc(&mut self, val: super::vals::Lpuart1txsrc) {
        self.0 = (self.0 & !(0x03 << 20usize)) | (((val.to_bits() as u32) & 0x03) << 20usize);
    }
    #[doc = "LPUART1 receive data source select."]
    #[must_use]
    #[inline(always)]
    pub const fn lpuart1rxsrc(&self) -> super::vals::Lpuart1rxsrc {
        let val = (self.0 >> 22usize) & 0x03;
        super::vals::Lpuart1rxsrc::from_bits(val as u8)
    }
    #[doc = "LPUART1 receive data source select."]
    #[inline(always)]
    pub const fn set_lpuart1rxsrc(&mut self, val: super::vals::Lpuart1rxsrc) {
        self.0 = (self.0 & !(0x03 << 22usize)) | (((val.to_bits() as u32) & 0x03) << 22usize);
    }
}
impl Default for Sopt5 {
    #[inline(always)]
    fn default() -> Sopt5 {
        Sopt5(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Sopt5 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Sopt5")
            .field("lpuart0txsrc", &self.lpuart0txsrc())
            .field("lpuart0rxsrc", &self.lpuart0rxsrc())
            .field("lpuart1txsrc", &self.lpuart1txsrc())
            .field("lpuart1rxsrc", &self.lpuart1rxsrc())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Sopt5 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Sopt5 {{ lpuart0txsrc: {:?}, lpuart0rxsrc: {:?}, lpuart1txsrc: {:?}, lpuart1rxsrc: {:?} }}",
            self.lpuart0txsrc(),
            self.lpuart0rxsrc(),
            self.lpuart1txsrc(),
            self.lpuart1rxsrc()
        )
    }
}
#[doc = "System Options Register 7."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Sopt7(pub u32);
impl Sopt7 {
    #[doc = "ADC0 trigger select."]
    #[must_use]
    #[inline(always)]
    pub const fn adc0trgsel(&self) -> super::vals::Adc0trgsel {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Adc0trgsel::from_bits(val as u8)
    }
    #[doc = "ADC0 trigger select."]
    #[inline(always)]
    pub const fn set_adc0trgsel(&mut self, val: super::vals::Adc0trgsel) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "ADC0 pretrigger select."]
    #[must_use]
    #[inline(always)]
    pub const fn adc0pretrgsel(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "ADC0 pretrigger select."]
    #[inline(always)]
    pub const fn set_adc0pretrgsel(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
}
impl Default for Sopt7 {
    #[inline(always)]
    fn default() -> Sopt7 {
        Sopt7(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Sopt7 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Sopt7")
            .field("adc0trgsel", &self.adc0trgsel())
            .field("adc0pretrgsel", &self.adc0pretrgsel())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Sopt7 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Sopt7 {{ adc0trgsel: {:?}, adc0pretrgsel: {=bool:?} }}",
            self.adc0trgsel(),
            self.adc0pretrgsel()
        )
    }
}
#[doc = "System Options Register 9."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Sopt9(pub u32);
impl Sopt9 {
    #[doc = "TPM1 channel 0 input capture source select."]
    #[must_use]
    #[inline(always)]
    pub const fn tpm1ch0src(&self) -> super::vals::Tpm1ch0src {
        let val = (self.0 >> 18usize) & 0x03;
        super::vals::Tpm1ch0src::from_bits(val as u8)
    }
    #[doc = "TPM1 channel 0 input capture source select."]
    #[inline(always)]
    pub const fn set_tpm1ch0src(&mut self, val: super::vals::Tpm1ch0src) {
        self.0 = (self.0 & !(0x03 << 18usize)) | (((val.to_bits() as u32) & 0x03) << 18usize);
    }
    #[doc = "TPM2 channel 0 input capture source select."]
    #[must_use]
    #[inline(always)]
    pub const fn tpm2ch0src(&self) -> super::vals::Tpm2ch0src {
        let val = (self.0 >> 20usize) & 0x03;
        super::vals::Tpm2ch0src::from_bits(val as u8)
    }
    #[doc = "TPM2 channel 0 input capture source select."]
    #[inline(always)]
    pub const fn set_tpm2ch0src(&mut self, val: super::vals::Tpm2ch0src) {
        self.0 = (self.0 & !(0x03 << 20usize)) | (((val.to_bits() as u32) & 0x03) << 20usize);
    }
    #[doc = "TPM0 External Clock Pin Select."]
    #[must_use]
    #[inline(always)]
    pub const fn tpm0clksel(&self) -> bool {
        let val = (self.0 >> 24usize) & 0x01;
        val != 0
    }
    #[doc = "TPM0 External Clock Pin Select."]
    #[inline(always)]
    pub const fn set_tpm0clksel(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
    }
    #[doc = "TPM1 External Clock Pin Select."]
    #[must_use]
    #[inline(always)]
    pub const fn tpm1clksel(&self) -> bool {
        let val = (self.0 >> 25usize) & 0x01;
        val != 0
    }
    #[doc = "TPM1 External Clock Pin Select."]
    #[inline(always)]
    pub const fn set_tpm1clksel(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
    }
    #[doc = "TPM2 External Clock Pin Select."]
    #[must_use]
    #[inline(always)]
    pub const fn tpm2clksel(&self) -> bool {
        let val = (self.0 >> 26usize) & 0x01;
        val != 0
    }
    #[doc = "TPM2 External Clock Pin Select."]
    #[inline(always)]
    pub const fn set_tpm2clksel(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
    }
}
impl Default for Sopt9 {
    #[inline(always)]
    fn default() -> Sopt9 {
        Sopt9(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Sopt9 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Sopt9")
            .field("tpm1ch0src", &self.tpm1ch0src())
            .field("tpm2ch0src", &self.tpm2ch0src())
            .field("tpm0clksel", &self.tpm0clksel())
            .field("tpm1clksel", &self.tpm1clksel())
            .field("tpm2clksel", &self.tpm2clksel())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Sopt9 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Sopt9 {{ tpm1ch0src: {:?}, tpm2ch0src: {:?}, tpm0clksel: {=bool:?}, tpm1clksel: {=bool:?}, tpm2clksel: {=bool:?} }}",
            self.tpm1ch0src(),
            self.tpm2ch0src(),
            self.tpm0clksel(),
            self.tpm1clksel(),
            self.tpm2clksel()
        )
    }
}
#[doc = "Unique Identification Register High."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Uidh(pub u32);
impl Uidh {
    #[doc = "Unique Identification."]
    #[must_use]
    #[inline(always)]
    pub const fn uid(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "Unique Identification."]
    #[inline(always)]
    pub const fn set_uid(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Uidh {
    #[inline(always)]
    fn default() -> Uidh {
        Uidh(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Uidh {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Uidh").field("uid", &self.uid()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Uidh {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Uidh {{ uid: {=u32:?} }}", self.uid())
    }
}
#[doc = "Unique Identification Register Low."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Uidl(pub u32);
impl Uidl {
    #[doc = "Unique Identification."]
    #[must_use]
    #[inline(always)]
    pub const fn uid(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "Unique Identification."]
    #[inline(always)]
    pub const fn set_uid(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Uidl {
    #[inline(always)]
    fn default() -> Uidl {
        Uidl(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Uidl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Uidl").field("uid", &self.uid()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Uidl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Uidl {{ uid: {=u32:?} }}", self.uid())
    }
}
#[doc = "Unique Identification Register Mid-High."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Uidmh(pub u32);
impl Uidmh {
    #[doc = "Unique Identification."]
    #[must_use]
    #[inline(always)]
    pub const fn uid(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "Unique Identification."]
    #[inline(always)]
    pub const fn set_uid(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Uidmh {
    #[inline(always)]
    fn default() -> Uidmh {
        Uidmh(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Uidmh {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Uidmh").field("uid", &self.uid()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Uidmh {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Uidmh {{ uid: {=u32:?} }}", self.uid())
    }
}
#[doc = "Unique Identification Register Mid Low."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Uidml(pub u32);
impl Uidml {
    #[doc = "Unique Identification."]
    #[must_use]
    #[inline(always)]
    pub const fn uid(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "Unique Identification."]
    #[inline(always)]
    pub const fn set_uid(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Uidml {
    #[inline(always)]
    fn default() -> Uidml {
        Uidml(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Uidml {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Uidml").field("uid", &self.uid()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Uidml {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Uidml {{ uid: {=u32:?} }}", self.uid())
    }
}
