#[doc = "ADC Configuration Register 1."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cfg1(pub u32);
impl Cfg1 {
    #[doc = "Input Clock Select."]
    #[must_use]
    #[inline(always)]
    pub const fn adiclk(&self) -> super::vals::Adiclk {
        let val = (self.0 >> 0usize) & 0x03;
        super::vals::Adiclk::from_bits(val as u8)
    }
    #[doc = "Input Clock Select."]
    #[inline(always)]
    pub const fn set_adiclk(&mut self, val: super::vals::Adiclk) {
        self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
    }
    #[doc = "Conversion mode selection."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Mode {
        let val = (self.0 >> 2usize) & 0x03;
        super::vals::Mode::from_bits(val as u8)
    }
    #[doc = "Conversion mode selection."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Mode) {
        self.0 = (self.0 & !(0x03 << 2usize)) | (((val.to_bits() as u32) & 0x03) << 2usize);
    }
    #[doc = "Sample Time Configuration."]
    #[must_use]
    #[inline(always)]
    pub const fn adlsmp(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Sample Time Configuration."]
    #[inline(always)]
    pub const fn set_adlsmp(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "Clock Divide Select."]
    #[must_use]
    #[inline(always)]
    pub const fn adiv(&self) -> super::vals::Adiv {
        let val = (self.0 >> 5usize) & 0x03;
        super::vals::Adiv::from_bits(val as u8)
    }
    #[doc = "Clock Divide Select."]
    #[inline(always)]
    pub const fn set_adiv(&mut self, val: super::vals::Adiv) {
        self.0 = (self.0 & !(0x03 << 5usize)) | (((val.to_bits() as u32) & 0x03) << 5usize);
    }
    #[doc = "Low-Power Configuration."]
    #[must_use]
    #[inline(always)]
    pub const fn adlpc(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Low-Power Configuration."]
    #[inline(always)]
    pub const fn set_adlpc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
}
impl Default for Cfg1 {
    #[inline(always)]
    fn default() -> Cfg1 {
        Cfg1(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Cfg1 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Cfg1")
            .field("adiclk", &self.adiclk())
            .field("mode", &self.mode())
            .field("adlsmp", &self.adlsmp())
            .field("adiv", &self.adiv())
            .field("adlpc", &self.adlpc())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Cfg1 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Cfg1 {{ adiclk: {:?}, mode: {:?}, adlsmp: {=bool:?}, adiv: {:?}, adlpc: {=bool:?} }}",
            self.adiclk(),
            self.mode(),
            self.adlsmp(),
            self.adiv(),
            self.adlpc()
        )
    }
}
#[doc = "ADC Configuration Register 2."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cfg2(pub u32);
impl Cfg2 {
    #[doc = "Long Sample Time Select."]
    #[must_use]
    #[inline(always)]
    pub const fn adlsts(&self) -> super::vals::Adlsts {
        let val = (self.0 >> 0usize) & 0x03;
        super::vals::Adlsts::from_bits(val as u8)
    }
    #[doc = "Long Sample Time Select."]
    #[inline(always)]
    pub const fn set_adlsts(&mut self, val: super::vals::Adlsts) {
        self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
    }
    #[doc = "High-Speed Configuration."]
    #[must_use]
    #[inline(always)]
    pub const fn adhsc(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "High-Speed Configuration."]
    #[inline(always)]
    pub const fn set_adhsc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Asynchronous Clock Output Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn adacken(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Asynchronous Clock Output Enable."]
    #[inline(always)]
    pub const fn set_adacken(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "ADC Mux Select."]
    #[must_use]
    #[inline(always)]
    pub const fn muxsel(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "ADC Mux Select."]
    #[inline(always)]
    pub const fn set_muxsel(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
}
impl Default for Cfg2 {
    #[inline(always)]
    fn default() -> Cfg2 {
        Cfg2(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Cfg2 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Cfg2")
            .field("adlsts", &self.adlsts())
            .field("adhsc", &self.adhsc())
            .field("adacken", &self.adacken())
            .field("muxsel", &self.muxsel())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Cfg2 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Cfg2 {{ adlsts: {:?}, adhsc: {=bool:?}, adacken: {=bool:?}, muxsel: {=bool:?} }}",
            self.adlsts(),
            self.adhsc(),
            self.adacken(),
            self.muxsel()
        )
    }
}
#[doc = "ADC Minus-Side General Calibration Value Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Clm0(pub u32);
impl Clm0 {
    #[doc = "Calibration Value."]
    #[must_use]
    #[inline(always)]
    pub const fn clm0(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x3f;
        val as u8
    }
    #[doc = "Calibration Value."]
    #[inline(always)]
    pub const fn set_clm0(&mut self, val: u8) {
        self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u32) & 0x3f) << 0usize);
    }
}
impl Default for Clm0 {
    #[inline(always)]
    fn default() -> Clm0 {
        Clm0(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Clm0 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Clm0").field("clm0", &self.clm0()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Clm0 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Clm0 {{ clm0: {=u8:?} }}", self.clm0())
    }
}
#[doc = "ADC Minus-Side General Calibration Value Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Clm1(pub u32);
impl Clm1 {
    #[doc = "Calibration Value."]
    #[must_use]
    #[inline(always)]
    pub const fn clm1(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x7f;
        val as u8
    }
    #[doc = "Calibration Value."]
    #[inline(always)]
    pub const fn set_clm1(&mut self, val: u8) {
        self.0 = (self.0 & !(0x7f << 0usize)) | (((val as u32) & 0x7f) << 0usize);
    }
}
impl Default for Clm1 {
    #[inline(always)]
    fn default() -> Clm1 {
        Clm1(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Clm1 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Clm1").field("clm1", &self.clm1()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Clm1 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Clm1 {{ clm1: {=u8:?} }}", self.clm1())
    }
}
#[doc = "ADC Minus-Side General Calibration Value Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Clm2(pub u32);
impl Clm2 {
    #[doc = "Calibration Value."]
    #[must_use]
    #[inline(always)]
    pub const fn clm2(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "Calibration Value."]
    #[inline(always)]
    pub const fn set_clm2(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
}
impl Default for Clm2 {
    #[inline(always)]
    fn default() -> Clm2 {
        Clm2(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Clm2 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Clm2").field("clm2", &self.clm2()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Clm2 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Clm2 {{ clm2: {=u8:?} }}", self.clm2())
    }
}
#[doc = "ADC Minus-Side General Calibration Value Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Clm3(pub u32);
impl Clm3 {
    #[doc = "Calibration Value."]
    #[must_use]
    #[inline(always)]
    pub const fn clm3(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0x01ff;
        val as u16
    }
    #[doc = "Calibration Value."]
    #[inline(always)]
    pub const fn set_clm3(&mut self, val: u16) {
        self.0 = (self.0 & !(0x01ff << 0usize)) | (((val as u32) & 0x01ff) << 0usize);
    }
}
impl Default for Clm3 {
    #[inline(always)]
    fn default() -> Clm3 {
        Clm3(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Clm3 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Clm3").field("clm3", &self.clm3()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Clm3 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Clm3 {{ clm3: {=u16:?} }}", self.clm3())
    }
}
#[doc = "ADC Minus-Side General Calibration Value Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Clm4(pub u32);
impl Clm4 {
    #[doc = "Calibration Value."]
    #[must_use]
    #[inline(always)]
    pub const fn clm4(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0x03ff;
        val as u16
    }
    #[doc = "Calibration Value."]
    #[inline(always)]
    pub const fn set_clm4(&mut self, val: u16) {
        self.0 = (self.0 & !(0x03ff << 0usize)) | (((val as u32) & 0x03ff) << 0usize);
    }
}
impl Default for Clm4 {
    #[inline(always)]
    fn default() -> Clm4 {
        Clm4(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Clm4 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Clm4").field("clm4", &self.clm4()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Clm4 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Clm4 {{ clm4: {=u16:?} }}", self.clm4())
    }
}
#[doc = "ADC Minus-Side General Calibration Value Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Clmd(pub u32);
impl Clmd {
    #[doc = "Calibration Value."]
    #[must_use]
    #[inline(always)]
    pub const fn clmd(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x3f;
        val as u8
    }
    #[doc = "Calibration Value."]
    #[inline(always)]
    pub const fn set_clmd(&mut self, val: u8) {
        self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u32) & 0x3f) << 0usize);
    }
}
impl Default for Clmd {
    #[inline(always)]
    fn default() -> Clmd {
        Clmd(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Clmd {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Clmd").field("clmd", &self.clmd()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Clmd {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Clmd {{ clmd: {=u8:?} }}", self.clmd())
    }
}
#[doc = "ADC Minus-Side General Calibration Value Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Clms(pub u32);
impl Clms {
    #[doc = "Calibration Value."]
    #[must_use]
    #[inline(always)]
    pub const fn clms(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x3f;
        val as u8
    }
    #[doc = "Calibration Value."]
    #[inline(always)]
    pub const fn set_clms(&mut self, val: u8) {
        self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u32) & 0x3f) << 0usize);
    }
}
impl Default for Clms {
    #[inline(always)]
    fn default() -> Clms {
        Clms(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Clms {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Clms").field("clms", &self.clms()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Clms {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Clms {{ clms: {=u8:?} }}", self.clms())
    }
}
#[doc = "ADC Plus-Side General Calibration Value Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Clp0(pub u32);
impl Clp0 {
    #[doc = "Calibration Value."]
    #[must_use]
    #[inline(always)]
    pub const fn clp0(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x3f;
        val as u8
    }
    #[doc = "Calibration Value."]
    #[inline(always)]
    pub const fn set_clp0(&mut self, val: u8) {
        self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u32) & 0x3f) << 0usize);
    }
}
impl Default for Clp0 {
    #[inline(always)]
    fn default() -> Clp0 {
        Clp0(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Clp0 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Clp0").field("clp0", &self.clp0()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Clp0 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Clp0 {{ clp0: {=u8:?} }}", self.clp0())
    }
}
#[doc = "ADC Plus-Side General Calibration Value Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Clp1(pub u32);
impl Clp1 {
    #[doc = "Calibration Value."]
    #[must_use]
    #[inline(always)]
    pub const fn clp1(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x7f;
        val as u8
    }
    #[doc = "Calibration Value."]
    #[inline(always)]
    pub const fn set_clp1(&mut self, val: u8) {
        self.0 = (self.0 & !(0x7f << 0usize)) | (((val as u32) & 0x7f) << 0usize);
    }
}
impl Default for Clp1 {
    #[inline(always)]
    fn default() -> Clp1 {
        Clp1(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Clp1 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Clp1").field("clp1", &self.clp1()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Clp1 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Clp1 {{ clp1: {=u8:?} }}", self.clp1())
    }
}
#[doc = "ADC Plus-Side General Calibration Value Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Clp2(pub u32);
impl Clp2 {
    #[doc = "Calibration Value."]
    #[must_use]
    #[inline(always)]
    pub const fn clp2(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "Calibration Value."]
    #[inline(always)]
    pub const fn set_clp2(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
}
impl Default for Clp2 {
    #[inline(always)]
    fn default() -> Clp2 {
        Clp2(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Clp2 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Clp2").field("clp2", &self.clp2()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Clp2 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Clp2 {{ clp2: {=u8:?} }}", self.clp2())
    }
}
#[doc = "ADC Plus-Side General Calibration Value Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Clp3(pub u32);
impl Clp3 {
    #[doc = "Calibration Value."]
    #[must_use]
    #[inline(always)]
    pub const fn clp3(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0x01ff;
        val as u16
    }
    #[doc = "Calibration Value."]
    #[inline(always)]
    pub const fn set_clp3(&mut self, val: u16) {
        self.0 = (self.0 & !(0x01ff << 0usize)) | (((val as u32) & 0x01ff) << 0usize);
    }
}
impl Default for Clp3 {
    #[inline(always)]
    fn default() -> Clp3 {
        Clp3(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Clp3 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Clp3").field("clp3", &self.clp3()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Clp3 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Clp3 {{ clp3: {=u16:?} }}", self.clp3())
    }
}
#[doc = "ADC Plus-Side General Calibration Value Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Clp4(pub u32);
impl Clp4 {
    #[doc = "Calibration Value."]
    #[must_use]
    #[inline(always)]
    pub const fn clp4(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0x03ff;
        val as u16
    }
    #[doc = "Calibration Value."]
    #[inline(always)]
    pub const fn set_clp4(&mut self, val: u16) {
        self.0 = (self.0 & !(0x03ff << 0usize)) | (((val as u32) & 0x03ff) << 0usize);
    }
}
impl Default for Clp4 {
    #[inline(always)]
    fn default() -> Clp4 {
        Clp4(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Clp4 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Clp4").field("clp4", &self.clp4()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Clp4 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Clp4 {{ clp4: {=u16:?} }}", self.clp4())
    }
}
#[doc = "ADC Plus-Side General Calibration Value Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Clpd(pub u32);
impl Clpd {
    #[doc = "Calibration Value."]
    #[must_use]
    #[inline(always)]
    pub const fn clpd(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x3f;
        val as u8
    }
    #[doc = "Calibration Value."]
    #[inline(always)]
    pub const fn set_clpd(&mut self, val: u8) {
        self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u32) & 0x3f) << 0usize);
    }
}
impl Default for Clpd {
    #[inline(always)]
    fn default() -> Clpd {
        Clpd(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Clpd {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Clpd").field("clpd", &self.clpd()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Clpd {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Clpd {{ clpd: {=u8:?} }}", self.clpd())
    }
}
#[doc = "ADC Plus-Side General Calibration Value Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Clps(pub u32);
impl Clps {
    #[doc = "Calibration Value."]
    #[must_use]
    #[inline(always)]
    pub const fn clps(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x3f;
        val as u8
    }
    #[doc = "Calibration Value."]
    #[inline(always)]
    pub const fn set_clps(&mut self, val: u8) {
        self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u32) & 0x3f) << 0usize);
    }
}
impl Default for Clps {
    #[inline(always)]
    fn default() -> Clps {
        Clps(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Clps {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Clps").field("clps", &self.clps()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Clps {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Clps {{ clps: {=u8:?} }}", self.clps())
    }
}
#[doc = "Compare Value Registers."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cv(pub u32);
impl Cv {
    #[doc = "Compare Value."]
    #[must_use]
    #[inline(always)]
    pub const fn cv(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Compare Value."]
    #[inline(always)]
    pub const fn set_cv(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
}
impl Default for Cv {
    #[inline(always)]
    fn default() -> Cv {
        Cv(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Cv {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Cv").field("cv", &self.cv()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Cv {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Cv {{ cv: {=u16:?} }}", self.cv())
    }
}
#[doc = "ADC Minus-Side Gain Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Mg(pub u32);
impl Mg {
    #[doc = "Minus-Side Gain."]
    #[must_use]
    #[inline(always)]
    pub const fn mg(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Minus-Side Gain."]
    #[inline(always)]
    pub const fn set_mg(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
}
impl Default for Mg {
    #[inline(always)]
    fn default() -> Mg {
        Mg(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Mg {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Mg").field("mg", &self.mg()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Mg {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Mg {{ mg: {=u16:?} }}", self.mg())
    }
}
#[doc = "ADC Offset Correction Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ofs(pub u32);
impl Ofs {
    #[doc = "Offset Error Correction Value."]
    #[must_use]
    #[inline(always)]
    pub const fn ofs(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Offset Error Correction Value."]
    #[inline(always)]
    pub const fn set_ofs(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
}
impl Default for Ofs {
    #[inline(always)]
    fn default() -> Ofs {
        Ofs(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ofs {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ofs").field("ofs", &self.ofs()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ofs {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ofs {{ ofs: {=u16:?} }}", self.ofs())
    }
}
#[doc = "ADC Plus-Side Gain Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pg(pub u32);
impl Pg {
    #[doc = "Plus-Side Gain."]
    #[must_use]
    #[inline(always)]
    pub const fn pg(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Plus-Side Gain."]
    #[inline(always)]
    pub const fn set_pg(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
}
impl Default for Pg {
    #[inline(always)]
    fn default() -> Pg {
        Pg(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Pg {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pg").field("pg", &self.pg()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pg {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Pg {{ pg: {=u16:?} }}", self.pg())
    }
}
#[doc = "ADC Data Result Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct R(pub u32);
impl R {
    #[doc = "Data result."]
    #[must_use]
    #[inline(always)]
    pub const fn d(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Data result."]
    #[inline(always)]
    pub const fn set_d(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
}
impl Default for R {
    #[inline(always)]
    fn default() -> R {
        R(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("R").field("d", &self.d()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for R {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "R {{ d: {=u16:?} }}", self.d())
    }
}
#[doc = "ADC Status and Control Registers 1."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Sc1(pub u32);
impl Sc1 {
    #[doc = "Input channel select."]
    #[must_use]
    #[inline(always)]
    pub const fn adch(&self) -> super::vals::Adch {
        let val = (self.0 >> 0usize) & 0x1f;
        super::vals::Adch::from_bits(val as u8)
    }
    #[doc = "Input channel select."]
    #[inline(always)]
    pub const fn set_adch(&mut self, val: super::vals::Adch) {
        self.0 = (self.0 & !(0x1f << 0usize)) | (((val.to_bits() as u32) & 0x1f) << 0usize);
    }
    #[doc = "Differential Mode Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn diff(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Differential Mode Enable."]
    #[inline(always)]
    pub const fn set_diff(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn aien(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Interrupt Enable."]
    #[inline(always)]
    pub const fn set_aien(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Conversion Complete Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn coco(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Conversion Complete Flag."]
    #[inline(always)]
    pub const fn set_coco(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
}
impl Default for Sc1 {
    #[inline(always)]
    fn default() -> Sc1 {
        Sc1(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Sc1 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Sc1")
            .field("adch", &self.adch())
            .field("diff", &self.diff())
            .field("aien", &self.aien())
            .field("coco", &self.coco())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Sc1 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Sc1 {{ adch: {:?}, diff: {=bool:?}, aien: {=bool:?}, coco: {=bool:?} }}",
            self.adch(),
            self.diff(),
            self.aien(),
            self.coco()
        )
    }
}
#[doc = "Status and Control Register 2."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Sc2(pub u32);
impl Sc2 {
    #[doc = "Voltage Reference Selection."]
    #[must_use]
    #[inline(always)]
    pub const fn refsel(&self) -> super::vals::Refsel {
        let val = (self.0 >> 0usize) & 0x03;
        super::vals::Refsel::from_bits(val as u8)
    }
    #[doc = "Voltage Reference Selection."]
    #[inline(always)]
    pub const fn set_refsel(&mut self, val: super::vals::Refsel) {
        self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
    }
    #[doc = "DMA Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn dmaen(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "DMA Enable."]
    #[inline(always)]
    pub const fn set_dmaen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Compare Function Range Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn acren(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Compare Function Range Enable."]
    #[inline(always)]
    pub const fn set_acren(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "Compare Function Greater Than Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn acfgt(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Compare Function Greater Than Enable."]
    #[inline(always)]
    pub const fn set_acfgt(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "Compare Function Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn acfe(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Compare Function Enable."]
    #[inline(always)]
    pub const fn set_acfe(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Conversion Trigger Select."]
    #[must_use]
    #[inline(always)]
    pub const fn adtrg(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Conversion Trigger Select."]
    #[inline(always)]
    pub const fn set_adtrg(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Conversion Active."]
    #[must_use]
    #[inline(always)]
    pub const fn adact(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Conversion Active."]
    #[inline(always)]
    pub const fn set_adact(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
}
impl Default for Sc2 {
    #[inline(always)]
    fn default() -> Sc2 {
        Sc2(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Sc2 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Sc2")
            .field("refsel", &self.refsel())
            .field("dmaen", &self.dmaen())
            .field("acren", &self.acren())
            .field("acfgt", &self.acfgt())
            .field("acfe", &self.acfe())
            .field("adtrg", &self.adtrg())
            .field("adact", &self.adact())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Sc2 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Sc2 {{ refsel: {:?}, dmaen: {=bool:?}, acren: {=bool:?}, acfgt: {=bool:?}, acfe: {=bool:?}, adtrg: {=bool:?}, adact: {=bool:?} }}",
            self.refsel(),
            self.dmaen(),
            self.acren(),
            self.acfgt(),
            self.acfe(),
            self.adtrg(),
            self.adact()
        )
    }
}
#[doc = "Status and Control Register 3."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Sc3(pub u32);
impl Sc3 {
    #[doc = "Hardware Average Select."]
    #[must_use]
    #[inline(always)]
    pub const fn avgs(&self) -> super::vals::Avgs {
        let val = (self.0 >> 0usize) & 0x03;
        super::vals::Avgs::from_bits(val as u8)
    }
    #[doc = "Hardware Average Select."]
    #[inline(always)]
    pub const fn set_avgs(&mut self, val: super::vals::Avgs) {
        self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
    }
    #[doc = "Hardware Average Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn avge(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Hardware Average Enable."]
    #[inline(always)]
    pub const fn set_avge(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Continuous Conversion Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn adco(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Continuous Conversion Enable."]
    #[inline(always)]
    pub const fn set_adco(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "Calibration Failed Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn calf(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Calibration Failed Flag."]
    #[inline(always)]
    pub const fn set_calf(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Calibration."]
    #[must_use]
    #[inline(always)]
    pub const fn cal(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Calibration."]
    #[inline(always)]
    pub const fn set_cal(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
}
impl Default for Sc3 {
    #[inline(always)]
    fn default() -> Sc3 {
        Sc3(0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Sc3 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Sc3")
            .field("avgs", &self.avgs())
            .field("avge", &self.avge())
            .field("adco", &self.adco())
            .field("calf", &self.calf())
            .field("cal", &self.cal())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Sc3 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Sc3 {{ avgs: {:?}, avge: {=bool:?}, adco: {=bool:?}, calf: {=bool:?}, cal: {=bool:?} }}",
            self.avgs(),
            self.avge(),
            self.adco(),
            self.calf(),
            self.cal()
        )
    }
}
