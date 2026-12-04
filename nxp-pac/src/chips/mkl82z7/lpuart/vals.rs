#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Idlecfg {
    #[doc = "1 idle character."]
    _000 = 0x0,
    #[doc = "2 idle characters."]
    _001 = 0x01,
    #[doc = "4 idle characters."]
    _010 = 0x02,
    #[doc = "8 idle characters."]
    _011 = 0x03,
    #[doc = "16 idle characters."]
    _100 = 0x04,
    #[doc = "32 idle characters."]
    _101 = 0x05,
    #[doc = "64 idle characters."]
    _110 = 0x06,
    #[doc = "128 idle characters."]
    _111 = 0x07,
}
impl Idlecfg {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Idlecfg {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Idlecfg {
    #[inline(always)]
    fn from(val: u8) -> Idlecfg {
        Idlecfg::from_bits(val)
    }
}
impl From<Idlecfg> for u8 {
    #[inline(always)]
    fn from(val: Idlecfg) -> u8 {
        Idlecfg::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Matcfg {
    #[doc = "Address Match Wakeup."]
    _00 = 0x0,
    #[doc = "Idle Match Wakeup."]
    _01 = 0x01,
    #[doc = "Match On and Match Off."]
    _10 = 0x02,
    #[doc = "Enables RWU on Data Match and Match On/Off for transmitter CTS input."]
    _11 = 0x03,
}
impl Matcfg {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Matcfg {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Matcfg {
    #[inline(always)]
    fn from(val: u8) -> Matcfg {
        Matcfg::from_bits(val)
    }
}
impl From<Matcfg> for u8 {
    #[inline(always)]
    fn from(val: Matcfg) -> u8 {
        Matcfg::to_bits(val)
    }
}
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
pub struct Rtswater(u8);
impl Rtswater {
    #[doc = "RTS asserts when the receiver FIFO is full or receiving a character that causes the FIFO to become full."]
    pub const _0: Self = Self(0x0);
    #[doc = "RTS asserts when the receive FIFO is less than or equal to the RXWATER configuration and negates when the receive FIFO is greater than the RXWATER configuration."]
    pub const _1: Self = Self(0x01);
}
impl Rtswater {
    pub const fn from_bits(val: u8) -> Rtswater {
        Self(val & 0xff)
    }
    pub const fn to_bits(self) -> u8 {
        self.0
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Rtswater {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        match self.0 {
            0x0 => f.write_str("_0"),
            0x01 => f.write_str("_1"),
            other => core::write!(f, "0x{:02X}", other),
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Rtswater {
    fn format(&self, f: defmt::Formatter) {
        match self.0 {
            0x0 => defmt::write!(f, "_0"),
            0x01 => defmt::write!(f, "_1"),
            other => defmt::write!(f, "0x{:02X}", other),
        }
    }
}
impl From<u8> for Rtswater {
    #[inline(always)]
    fn from(val: u8) -> Rtswater {
        Rtswater::from_bits(val)
    }
}
impl From<Rtswater> for u8 {
    #[inline(always)]
    fn from(val: Rtswater) -> u8 {
        Rtswater::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Rxfifosize {
    #[doc = "Receive FIFO/Buffer depth = 1 dataword."]
    _000 = 0x0,
    #[doc = "Receive FIFO/Buffer depth = 4 datawords."]
    _001 = 0x01,
    #[doc = "Receive FIFO/Buffer depth = 8 datawords."]
    _010 = 0x02,
    #[doc = "Receive FIFO/Buffer depth = 16 datawords."]
    _011 = 0x03,
    #[doc = "Receive FIFO/Buffer depth = 32 datawords."]
    _100 = 0x04,
    #[doc = "Receive FIFO/Buffer depth = 64 datawords."]
    _101 = 0x05,
    #[doc = "Receive FIFO/Buffer depth = 128 datawords."]
    _110 = 0x06,
    #[doc = "Receive FIFO/Buffer depth = 256 datawords."]
    _111 = 0x07,
}
impl Rxfifosize {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Rxfifosize {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Rxfifosize {
    #[inline(always)]
    fn from(val: u8) -> Rxfifosize {
        Rxfifosize::from_bits(val)
    }
}
impl From<Rxfifosize> for u8 {
    #[inline(always)]
    fn from(val: Rxfifosize) -> u8 {
        Rxfifosize::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Rxiden {
    #[doc = "Disable RDRF assertion due to partially filled FIFO when receiver is idle."]
    _000 = 0x0,
    #[doc = "Enable RDRF assertion due to partially filled FIFO when receiver is idle for 1 character."]
    _001 = 0x01,
    #[doc = "Enable RDRF assertion due to partially filled FIFO when receiver is idle for 2 characters."]
    _010 = 0x02,
    #[doc = "Enable RDRF assertion due to partially filled FIFO when receiver is idle for 4 characters."]
    _011 = 0x03,
    #[doc = "Enable RDRF assertion due to partially filled FIFO when receiver is idle for 8 characters."]
    _100 = 0x04,
    #[doc = "Enable RDRF assertion due to partially filled FIFO when receiver is idle for 16 characters."]
    _101 = 0x05,
    #[doc = "Enable RDRF assertion due to partially filled FIFO when receiver is idle for 32 characters."]
    _110 = 0x06,
    #[doc = "Enable RDRF assertion due to partially filled FIFO when receiver is idle for 64 characters."]
    _111 = 0x07,
}
impl Rxiden {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Rxiden {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Rxiden {
    #[inline(always)]
    fn from(val: u8) -> Rxiden {
        Rxiden::from_bits(val)
    }
}
impl From<Rxiden> for u8 {
    #[inline(always)]
    fn from(val: Rxiden) -> u8 {
        Rxiden::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Tnp {
    #[doc = "1/OSR."]
    _00 = 0x0,
    #[doc = "2/OSR."]
    _01 = 0x01,
    #[doc = "3/OSR."]
    _10 = 0x02,
    #[doc = "4/OSR."]
    _11 = 0x03,
}
impl Tnp {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Tnp {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Tnp {
    #[inline(always)]
    fn from(val: u8) -> Tnp {
        Tnp::from_bits(val)
    }
}
impl From<Tnp> for u8 {
    #[inline(always)]
    fn from(val: Tnp) -> u8 {
        Tnp::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Txfifosize {
    #[doc = "Transmit FIFO/Buffer depth = 1 dataword."]
    _000 = 0x0,
    #[doc = "Transmit FIFO/Buffer depth = 4 datawords."]
    _001 = 0x01,
    #[doc = "Transmit FIFO/Buffer depth = 8 datawords."]
    _010 = 0x02,
    #[doc = "Transmit FIFO/Buffer depth = 16 datawords."]
    _011 = 0x03,
    #[doc = "Transmit FIFO/Buffer depth = 32 datawords."]
    _100 = 0x04,
    #[doc = "Transmit FIFO/Buffer depth = 64 datawords."]
    _101 = 0x05,
    #[doc = "Transmit FIFO/Buffer depth = 128 datawords."]
    _110 = 0x06,
    #[doc = "Transmit FIFO/Buffer depth = 256 datawords."]
    _111 = 0x07,
}
impl Txfifosize {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Txfifosize {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Txfifosize {
    #[inline(always)]
    fn from(val: u8) -> Txfifosize {
        Txfifosize::from_bits(val)
    }
}
impl From<Txfifosize> for u8 {
    #[inline(always)]
    fn from(val: Txfifosize) -> u8 {
        Txfifosize::to_bits(val)
    }
}
