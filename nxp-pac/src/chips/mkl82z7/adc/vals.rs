#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Adch {
    #[doc = "When DIFF=0, DADP0 is selected as input; when DIFF=1, DAD0 is selected as input."]
    _00000 = 0x0,
    #[doc = "When DIFF=0, DADP1 is selected as input; when DIFF=1, DAD1 is selected as input."]
    _00001 = 0x01,
    #[doc = "When DIFF=0, DADP2 is selected as input; when DIFF=1, DAD2 is selected as input."]
    _00010 = 0x02,
    #[doc = "When DIFF=0, DADP3 is selected as input; when DIFF=1, DAD3 is selected as input."]
    _00011 = 0x03,
    #[doc = "When DIFF=0, AD4 is selected as input; when DIFF=1, it is reserved."]
    _00100 = 0x04,
    #[doc = "When DIFF=0, AD5 is selected as input; when DIFF=1, it is reserved."]
    _00101 = 0x05,
    #[doc = "When DIFF=0, AD6 is selected as input; when DIFF=1, it is reserved."]
    _00110 = 0x06,
    #[doc = "When DIFF=0, AD7 is selected as input; when DIFF=1, it is reserved."]
    _00111 = 0x07,
    #[doc = "When DIFF=0, AD8 is selected as input; when DIFF=1, it is reserved."]
    _01000 = 0x08,
    #[doc = "When DIFF=0, AD9 is selected as input; when DIFF=1, it is reserved."]
    _01001 = 0x09,
    #[doc = "When DIFF=0, AD10 is selected as input; when DIFF=1, it is reserved."]
    _01010 = 0x0a,
    #[doc = "When DIFF=0, AD11 is selected as input; when DIFF=1, it is reserved."]
    _01011 = 0x0b,
    #[doc = "When DIFF=0, AD12 is selected as input; when DIFF=1, it is reserved."]
    _01100 = 0x0c,
    #[doc = "When DIFF=0, AD13 is selected as input; when DIFF=1, it is reserved."]
    _01101 = 0x0d,
    #[doc = "When DIFF=0, AD14 is selected as input; when DIFF=1, it is reserved."]
    _01110 = 0x0e,
    #[doc = "When DIFF=0, AD15 is selected as input; when DIFF=1, it is reserved."]
    _01111 = 0x0f,
    #[doc = "When DIFF=0, AD16 is selected as input; when DIFF=1, it is reserved."]
    _10000 = 0x10,
    #[doc = "When DIFF=0, AD17 is selected as input; when DIFF=1, it is reserved."]
    _10001 = 0x11,
    #[doc = "When DIFF=0, AD18 is selected as input; when DIFF=1, it is reserved."]
    _10010 = 0x12,
    #[doc = "When DIFF=0, AD19 is selected as input; when DIFF=1, it is reserved."]
    _10011 = 0x13,
    #[doc = "When DIFF=0, AD20 is selected as input; when DIFF=1, it is reserved."]
    _10100 = 0x14,
    #[doc = "When DIFF=0, AD21 is selected as input; when DIFF=1, it is reserved."]
    _10101 = 0x15,
    #[doc = "When DIFF=0, AD22 is selected as input; when DIFF=1, it is reserved."]
    _10110 = 0x16,
    #[doc = "When DIFF=0, AD23 is selected as input; when DIFF=1, it is reserved."]
    _10111 = 0x17,
    _RESERVED_18 = 0x18,
    _RESERVED_19 = 0x19,
    #[doc = "When DIFF=0, Temp Sensor (single-ended) is selected as input; when DIFF=1, Temp Sensor (differential) is selected as input."]
    _11010 = 0x1a,
    #[doc = "When DIFF=0, Bandgap (single-ended) is selected as input; when DIFF=1, Bandgap (differential) is selected as input."]
    _11011 = 0x1b,
    _RESERVED_1c = 0x1c,
    #[doc = "When DIFF=0,VREFSH is selected as input; when DIFF=1, -VREFSH (differential) is selected as input. Voltage reference selected is determined by SC2\\[REFSEL\\]."]
    _11101 = 0x1d,
    #[doc = "When DIFF=0,VREFSL is selected as input; when DIFF=1, it is reserved. Voltage reference selected is determined by SC2\\[REFSEL\\]."]
    _11110 = 0x1e,
    #[doc = "Module is disabled."]
    _11111 = 0x1f,
}
impl Adch {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Adch {
        unsafe { core::mem::transmute(val & 0x1f) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Adch {
    #[inline(always)]
    fn from(val: u8) -> Adch {
        Adch::from_bits(val)
    }
}
impl From<Adch> for u8 {
    #[inline(always)]
    fn from(val: Adch) -> u8 {
        Adch::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Adiclk {
    #[doc = "Bus clock."]
    _00 = 0x0,
    #[doc = "Alternate clock 2 (ALTCLK2)."]
    _01 = 0x01,
    #[doc = "Alternate clock (ALTCLK)."]
    _10 = 0x02,
    #[doc = "Asynchronous clock (ADACK)."]
    _11 = 0x03,
}
impl Adiclk {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Adiclk {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Adiclk {
    #[inline(always)]
    fn from(val: u8) -> Adiclk {
        Adiclk::from_bits(val)
    }
}
impl From<Adiclk> for u8 {
    #[inline(always)]
    fn from(val: Adiclk) -> u8 {
        Adiclk::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Adiv {
    #[doc = "The divide ratio is 1 and the clock rate is input clock."]
    _00 = 0x0,
    #[doc = "The divide ratio is 2 and the clock rate is (input clock)/2."]
    _01 = 0x01,
    #[doc = "The divide ratio is 4 and the clock rate is (input clock)/4."]
    _10 = 0x02,
    #[doc = "The divide ratio is 8 and the clock rate is (input clock)/8."]
    _11 = 0x03,
}
impl Adiv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Adiv {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Adiv {
    #[inline(always)]
    fn from(val: u8) -> Adiv {
        Adiv::from_bits(val)
    }
}
impl From<Adiv> for u8 {
    #[inline(always)]
    fn from(val: Adiv) -> u8 {
        Adiv::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Adlsts {
    #[doc = "Default longest sample time; 20 extra ADCK cycles; 24 ADCK cycles total."]
    _00 = 0x0,
    #[doc = "12 extra ADCK cycles; 16 ADCK cycles total sample time."]
    _01 = 0x01,
    #[doc = "6 extra ADCK cycles; 10 ADCK cycles total sample time."]
    _10 = 0x02,
    #[doc = "2 extra ADCK cycles; 6 ADCK cycles total sample time."]
    _11 = 0x03,
}
impl Adlsts {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Adlsts {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Adlsts {
    #[inline(always)]
    fn from(val: u8) -> Adlsts {
        Adlsts::from_bits(val)
    }
}
impl From<Adlsts> for u8 {
    #[inline(always)]
    fn from(val: Adlsts) -> u8 {
        Adlsts::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Avgs {
    #[doc = "4 samples averaged."]
    _00 = 0x0,
    #[doc = "8 samples averaged."]
    _01 = 0x01,
    #[doc = "16 samples averaged."]
    _10 = 0x02,
    #[doc = "32 samples averaged."]
    _11 = 0x03,
}
impl Avgs {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Avgs {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Avgs {
    #[inline(always)]
    fn from(val: u8) -> Avgs {
        Avgs::from_bits(val)
    }
}
impl From<Avgs> for u8 {
    #[inline(always)]
    fn from(val: Avgs) -> u8 {
        Avgs::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Mode {
    #[doc = "When DIFF=0:It is single-ended 8-bit conversion; when DIFF=1, it is differential 9-bit conversion with 2's complement output."]
    _00 = 0x0,
    #[doc = "When DIFF=0:It is single-ended 12-bit conversion ; when DIFF=1, it is differential 13-bit conversion with 2's complement output."]
    _01 = 0x01,
    #[doc = "When DIFF=0:It is single-ended 10-bit conversion. ; when DIFF=1, it is differential 11-bit conversion with 2's complement output."]
    _10 = 0x02,
    #[doc = "When DIFF=0:It is single-ended 16-bit conversion..; when DIFF=1, it is differential 16-bit conversion with 2's complement output."]
    _11 = 0x03,
}
impl Mode {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Mode {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Mode {
    #[inline(always)]
    fn from(val: u8) -> Mode {
        Mode::from_bits(val)
    }
}
impl From<Mode> for u8 {
    #[inline(always)]
    fn from(val: Mode) -> u8 {
        Mode::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Refsel {
    #[doc = "Default voltage reference pin pair, that is, external pins VREFH and VREFL."]
    _00 = 0x0,
    #[doc = "Alternate reference pair, that is, VALTH and VALTL . This pair may be additional external pins or internal sources depending on the MCU configuration. See the chip configuration information for details specific to this MCU."]
    _01 = 0x01,
    _RESERVED_2 = 0x02,
    _RESERVED_3 = 0x03,
}
impl Refsel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Refsel {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Refsel {
    #[inline(always)]
    fn from(val: u8) -> Refsel {
        Refsel::from_bits(val)
    }
}
impl From<Refsel> for u8 {
    #[inline(always)]
    fn from(val: Refsel) -> u8 {
        Refsel::to_bits(val)
    }
}
