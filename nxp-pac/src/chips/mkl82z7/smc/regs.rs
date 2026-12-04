#[doc = "Power Mode Control register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pmctrl(pub u8);
impl Pmctrl {
    #[doc = "Stop Mode Control."]
    #[must_use]
    #[inline(always)]
    pub const fn stopm(&self) -> super::vals::Stopm {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::Stopm::from_bits(val as u8)
    }
    #[doc = "Stop Mode Control."]
    #[inline(always)]
    pub const fn set_stopm(&mut self, val: super::vals::Stopm) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u8) & 0x07) << 0usize);
    }
    #[doc = "Stop Aborted."]
    #[must_use]
    #[inline(always)]
    pub const fn stopa(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Stop Aborted."]
    #[inline(always)]
    pub const fn set_stopa(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u8) & 0x01) << 3usize);
    }
    #[doc = "Run Mode Control."]
    #[must_use]
    #[inline(always)]
    pub const fn runm(&self) -> super::vals::Runm {
        let val = (self.0 >> 5usize) & 0x03;
        super::vals::Runm::from_bits(val as u8)
    }
    #[doc = "Run Mode Control."]
    #[inline(always)]
    pub const fn set_runm(&mut self, val: super::vals::Runm) {
        self.0 = (self.0 & !(0x03 << 5usize)) | (((val.to_bits() as u8) & 0x03) << 5usize);
    }
}
impl Default for Pmctrl {
    #[inline(always)]
    fn default() -> Pmctrl {
        Pmctrl(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Pmctrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pmctrl")
            .field("stopm", &self.stopm())
            .field("stopa", &self.stopa())
            .field("runm", &self.runm())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pmctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pmctrl {{ stopm: {:?}, stopa: {=bool:?}, runm: {:?} }}",
            self.stopm(),
            self.stopa(),
            self.runm()
        )
    }
}
#[doc = "Power Mode Protection register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pmprot(pub u8);
impl Pmprot {
    #[doc = "Allow Very-Low-Leakage Stop Mode."]
    #[must_use]
    #[inline(always)]
    pub const fn avlls(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Allow Very-Low-Leakage Stop Mode."]
    #[inline(always)]
    pub const fn set_avlls(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u8) & 0x01) << 1usize);
    }
    #[doc = "Allow Low-Leakage Stop Mode."]
    #[must_use]
    #[inline(always)]
    pub const fn alls(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Allow Low-Leakage Stop Mode."]
    #[inline(always)]
    pub const fn set_alls(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u8) & 0x01) << 3usize);
    }
    #[doc = "Allow Very-Low-Power Modes."]
    #[must_use]
    #[inline(always)]
    pub const fn avlp(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Allow Very-Low-Power Modes."]
    #[inline(always)]
    pub const fn set_avlp(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u8) & 0x01) << 5usize);
    }
    #[doc = "Allow High Speed Run mode."]
    #[must_use]
    #[inline(always)]
    pub const fn ahsrun(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Allow High Speed Run mode."]
    #[inline(always)]
    pub const fn set_ahsrun(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u8) & 0x01) << 7usize);
    }
}
impl Default for Pmprot {
    #[inline(always)]
    fn default() -> Pmprot {
        Pmprot(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Pmprot {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pmprot")
            .field("avlls", &self.avlls())
            .field("alls", &self.alls())
            .field("avlp", &self.avlp())
            .field("ahsrun", &self.ahsrun())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pmprot {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pmprot {{ avlls: {=bool:?}, alls: {=bool:?}, avlp: {=bool:?}, ahsrun: {=bool:?} }}",
            self.avlls(),
            self.alls(),
            self.avlp(),
            self.ahsrun()
        )
    }
}
#[doc = "Power Mode Status register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pmstat(pub u8);
impl Pmstat {
    #[doc = "Power Mode Status."]
    #[must_use]
    #[inline(always)]
    pub const fn pmstat(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "Power Mode Status."]
    #[inline(always)]
    pub const fn set_pmstat(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u8) & 0xff) << 0usize);
    }
}
impl Default for Pmstat {
    #[inline(always)]
    fn default() -> Pmstat {
        Pmstat(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Pmstat {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pmstat")
            .field("pmstat", &self.pmstat())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pmstat {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Pmstat {{ pmstat: {=u8:?} }}", self.pmstat())
    }
}
#[doc = "Stop Control Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Stopctrl(pub u8);
impl Stopctrl {
    #[doc = "LLS or VLLS Mode Control."]
    #[must_use]
    #[inline(always)]
    pub const fn llsm(&self) -> super::vals::Llsm {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::Llsm::from_bits(val as u8)
    }
    #[doc = "LLS or VLLS Mode Control."]
    #[inline(always)]
    pub const fn set_llsm(&mut self, val: super::vals::Llsm) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u8) & 0x07) << 0usize);
    }
    #[doc = "LPO Power Option."]
    #[must_use]
    #[inline(always)]
    pub const fn lpopo(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "LPO Power Option."]
    #[inline(always)]
    pub const fn set_lpopo(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u8) & 0x01) << 3usize);
    }
    #[doc = "POR Power Option."]
    #[must_use]
    #[inline(always)]
    pub const fn porpo(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "POR Power Option."]
    #[inline(always)]
    pub const fn set_porpo(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u8) & 0x01) << 5usize);
    }
    #[doc = "Partial Stop Option."]
    #[must_use]
    #[inline(always)]
    pub const fn pstopo(&self) -> super::vals::Pstopo {
        let val = (self.0 >> 6usize) & 0x03;
        super::vals::Pstopo::from_bits(val as u8)
    }
    #[doc = "Partial Stop Option."]
    #[inline(always)]
    pub const fn set_pstopo(&mut self, val: super::vals::Pstopo) {
        self.0 = (self.0 & !(0x03 << 6usize)) | (((val.to_bits() as u8) & 0x03) << 6usize);
    }
}
impl Default for Stopctrl {
    #[inline(always)]
    fn default() -> Stopctrl {
        Stopctrl(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Stopctrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Stopctrl")
            .field("llsm", &self.llsm())
            .field("lpopo", &self.lpopo())
            .field("porpo", &self.porpo())
            .field("pstopo", &self.pstopo())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Stopctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Stopctrl {{ llsm: {:?}, lpopo: {=bool:?}, porpo: {=bool:?}, pstopo: {:?} }}",
            self.llsm(),
            self.lpopo(),
            self.porpo(),
            self.pstopo()
        )
    }
}
