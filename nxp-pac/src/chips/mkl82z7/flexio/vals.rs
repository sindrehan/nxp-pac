#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
pub struct Feature(u16);
impl Feature {
    #[doc = "Standard features implemented."]
    pub const _0: Self = Self(0x0);
    #[doc = "Supports state, logic and parallel modes."]
    pub const _1: Self = Self(0x01);
}
impl Feature {
    pub const fn from_bits(val: u16) -> Feature {
        Self(val & 0xffff)
    }
    pub const fn to_bits(self) -> u16 {
        self.0
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Feature {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        match self.0 {
            0x0 => f.write_str("_0"),
            0x01 => f.write_str("_1"),
            other => core::write!(f, "0x{:02X}", other),
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Feature {
    fn format(&self, f: defmt::Formatter) {
        match self.0 {
            0x0 => defmt::write!(f, "_0"),
            0x01 => defmt::write!(f, "_1"),
            other => defmt::write!(f, "0x{:02X}", other),
        }
    }
}
impl From<u16> for Feature {
    #[inline(always)]
    fn from(val: u16) -> Feature {
        Feature::from_bits(val)
    }
}
impl From<Feature> for u16 {
    #[inline(always)]
    fn from(val: Feature) -> u16 {
        Feature::to_bits(val)
    }
}
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
pub struct Sef(u8);
impl Sef {
    #[doc = "Shifter Error Flag is clear."]
    pub const _0: Self = Self(0x0);
    #[doc = "Shifter Error Flag is set."]
    pub const _1: Self = Self(0x01);
}
impl Sef {
    pub const fn from_bits(val: u8) -> Sef {
        Self(val & 0xff)
    }
    pub const fn to_bits(self) -> u8 {
        self.0
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Sef {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        match self.0 {
            0x0 => f.write_str("_0"),
            0x01 => f.write_str("_1"),
            other => core::write!(f, "0x{:02X}", other),
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Sef {
    fn format(&self, f: defmt::Formatter) {
        match self.0 {
            0x0 => defmt::write!(f, "_0"),
            0x01 => defmt::write!(f, "_1"),
            other => defmt::write!(f, "0x{:02X}", other),
        }
    }
}
impl From<u8> for Sef {
    #[inline(always)]
    fn from(val: u8) -> Sef {
        Sef::from_bits(val)
    }
}
impl From<Sef> for u8 {
    #[inline(always)]
    fn from(val: Sef) -> u8 {
        Sef::to_bits(val)
    }
}
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
pub struct Seie(u8);
impl Seie {
    #[doc = "Shifter Error Flag interrupt disabled."]
    pub const _0: Self = Self(0x0);
    #[doc = "Shifter Error Flag interrupt enabled."]
    pub const _1: Self = Self(0x01);
}
impl Seie {
    pub const fn from_bits(val: u8) -> Seie {
        Self(val & 0xff)
    }
    pub const fn to_bits(self) -> u8 {
        self.0
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Seie {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        match self.0 {
            0x0 => f.write_str("_0"),
            0x01 => f.write_str("_1"),
            other => core::write!(f, "0x{:02X}", other),
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Seie {
    fn format(&self, f: defmt::Formatter) {
        match self.0 {
            0x0 => defmt::write!(f, "_0"),
            0x01 => defmt::write!(f, "_1"),
            other => defmt::write!(f, "0x{:02X}", other),
        }
    }
}
impl From<u8> for Seie {
    #[inline(always)]
    fn from(val: u8) -> Seie {
        Seie::from_bits(val)
    }
}
impl From<Seie> for u8 {
    #[inline(always)]
    fn from(val: Seie) -> u8 {
        Seie::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum ShiftctlPincfg {
    #[doc = "Shifter pin output disabled."]
    _00 = 0x0,
    #[doc = "Shifter pin open drain or bidirectional output enable."]
    _01 = 0x01,
    #[doc = "Shifter pin bidirectional output data."]
    _10 = 0x02,
    #[doc = "Shifter pin output."]
    _11 = 0x03,
}
impl ShiftctlPincfg {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> ShiftctlPincfg {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for ShiftctlPincfg {
    #[inline(always)]
    fn from(val: u8) -> ShiftctlPincfg {
        ShiftctlPincfg::from_bits(val)
    }
}
impl From<ShiftctlPincfg> for u8 {
    #[inline(always)]
    fn from(val: ShiftctlPincfg) -> u8 {
        ShiftctlPincfg::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Smod {
    #[doc = "Disabled."]
    _000 = 0x0,
    #[doc = "Receive mode. Captures the current Shifter content into the SHIFTBUF on expiration of the Timer."]
    _001 = 0x01,
    #[doc = "Transmit mode. Load SHIFTBUF contents into the Shifter on expiration of the Timer."]
    _010 = 0x02,
    _RESERVED_3 = 0x03,
    #[doc = "Match Store mode. Shifter data is compared to SHIFTBUF content on expiration of the Timer."]
    _100 = 0x04,
    #[doc = "Match Continuous mode. Shifter data is continuously compared to SHIFTBUF contents."]
    _101 = 0x05,
    #[doc = "State mode. SHIFTBUF contents are used for storing programmable state attributes."]
    _110 = 0x06,
    #[doc = "Logic mode. SHIFTBUF contents are used for implementing programmable logic look up table."]
    _111 = 0x07,
}
impl Smod {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Smod {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Smod {
    #[inline(always)]
    fn from(val: u8) -> Smod {
        Smod::from_bits(val)
    }
}
impl From<Smod> for u8 {
    #[inline(always)]
    fn from(val: Smod) -> u8 {
        Smod::to_bits(val)
    }
}
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
pub struct Ssde(u8);
impl Ssde {
    #[doc = "Shifter Status Flag DMA request is disabled."]
    pub const _0: Self = Self(0x0);
    #[doc = "Shifter Status Flag DMA request is enabled."]
    pub const _1: Self = Self(0x01);
}
impl Ssde {
    pub const fn from_bits(val: u8) -> Ssde {
        Self(val & 0xff)
    }
    pub const fn to_bits(self) -> u8 {
        self.0
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ssde {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        match self.0 {
            0x0 => f.write_str("_0"),
            0x01 => f.write_str("_1"),
            other => core::write!(f, "0x{:02X}", other),
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ssde {
    fn format(&self, f: defmt::Formatter) {
        match self.0 {
            0x0 => defmt::write!(f, "_0"),
            0x01 => defmt::write!(f, "_1"),
            other => defmt::write!(f, "0x{:02X}", other),
        }
    }
}
impl From<u8> for Ssde {
    #[inline(always)]
    fn from(val: u8) -> Ssde {
        Ssde::from_bits(val)
    }
}
impl From<Ssde> for u8 {
    #[inline(always)]
    fn from(val: Ssde) -> u8 {
        Ssde::to_bits(val)
    }
}
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
pub struct Ssf(u8);
impl Ssf {
    #[doc = "Status flag is clear."]
    pub const _0: Self = Self(0x0);
    #[doc = "Status flag is set."]
    pub const _1: Self = Self(0x01);
}
impl Ssf {
    pub const fn from_bits(val: u8) -> Ssf {
        Self(val & 0xff)
    }
    pub const fn to_bits(self) -> u8 {
        self.0
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ssf {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        match self.0 {
            0x0 => f.write_str("_0"),
            0x01 => f.write_str("_1"),
            other => core::write!(f, "0x{:02X}", other),
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ssf {
    fn format(&self, f: defmt::Formatter) {
        match self.0 {
            0x0 => defmt::write!(f, "_0"),
            0x01 => defmt::write!(f, "_1"),
            other => defmt::write!(f, "0x{:02X}", other),
        }
    }
}
impl From<u8> for Ssf {
    #[inline(always)]
    fn from(val: u8) -> Ssf {
        Ssf::from_bits(val)
    }
}
impl From<Ssf> for u8 {
    #[inline(always)]
    fn from(val: Ssf) -> u8 {
        Ssf::to_bits(val)
    }
}
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
pub struct Ssie(u8);
impl Ssie {
    #[doc = "Shifter Status Flag interrupt disabled."]
    pub const _0: Self = Self(0x0);
    #[doc = "Shifter Status Flag interrupt enabled."]
    pub const _1: Self = Self(0x01);
}
impl Ssie {
    pub const fn from_bits(val: u8) -> Ssie {
        Self(val & 0xff)
    }
    pub const fn to_bits(self) -> u8 {
        self.0
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Ssie {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        match self.0 {
            0x0 => f.write_str("_0"),
            0x01 => f.write_str("_1"),
            other => core::write!(f, "0x{:02X}", other),
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ssie {
    fn format(&self, f: defmt::Formatter) {
        match self.0 {
            0x0 => defmt::write!(f, "_0"),
            0x01 => defmt::write!(f, "_1"),
            other => defmt::write!(f, "0x{:02X}", other),
        }
    }
}
impl From<u8> for Ssie {
    #[inline(always)]
    fn from(val: u8) -> Ssie {
        Ssie::from_bits(val)
    }
}
impl From<Ssie> for u8 {
    #[inline(always)]
    fn from(val: Ssie) -> u8 {
        Ssie::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Sstart {
    #[doc = "Start bit disabled for transmitter/receiver/match store, transmitter loads data on enable."]
    _00 = 0x0,
    #[doc = "Start bit disabled for transmitter/receiver/match store, transmitter loads data on first shift."]
    _01 = 0x01,
    #[doc = "Transmitter outputs start bit value 0 before loading data on first shift, receiver/match store sets error flag if start bit is not 0."]
    _10 = 0x02,
    #[doc = "Transmitter outputs start bit value 1 before loading data on first shift, receiver/match store sets error flag if start bit is not 1."]
    _11 = 0x03,
}
impl Sstart {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Sstart {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Sstart {
    #[inline(always)]
    fn from(val: u8) -> Sstart {
        Sstart::from_bits(val)
    }
}
impl From<Sstart> for u8 {
    #[inline(always)]
    fn from(val: Sstart) -> u8 {
        Sstart::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Sstop {
    #[doc = "Stop bit disabled for transmitter/receiver/match store."]
    _00 = 0x0,
    #[doc = "Reserved for transmitter/receiver/match store."]
    _01 = 0x01,
    #[doc = "Transmitter outputs stop bit value 0 on store, receiver/match store sets error flag if stop bit is not 0."]
    _10 = 0x02,
    #[doc = "Transmitter outputs stop bit value 1 on store, receiver/match store sets error flag if stop bit is not 1."]
    _11 = 0x03,
}
impl Sstop {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Sstop {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Sstop {
    #[inline(always)]
    fn from(val: u8) -> Sstop {
        Sstop::from_bits(val)
    }
}
impl From<Sstop> for u8 {
    #[inline(always)]
    fn from(val: Sstop) -> u8 {
        Sstop::to_bits(val)
    }
}
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
pub struct Teie(u8);
impl Teie {
    #[doc = "Timer Status Flag interrupt is disabled."]
    pub const _0: Self = Self(0x0);
    #[doc = "Timer Status Flag interrupt is enabled."]
    pub const _1: Self = Self(0x01);
}
impl Teie {
    pub const fn from_bits(val: u8) -> Teie {
        Self(val & 0xff)
    }
    pub const fn to_bits(self) -> u8 {
        self.0
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Teie {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        match self.0 {
            0x0 => f.write_str("_0"),
            0x01 => f.write_str("_1"),
            other => core::write!(f, "0x{:02X}", other),
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Teie {
    fn format(&self, f: defmt::Formatter) {
        match self.0 {
            0x0 => defmt::write!(f, "_0"),
            0x01 => defmt::write!(f, "_1"),
            other => defmt::write!(f, "0x{:02X}", other),
        }
    }
}
impl From<u8> for Teie {
    #[inline(always)]
    fn from(val: u8) -> Teie {
        Teie::from_bits(val)
    }
}
impl From<Teie> for u8 {
    #[inline(always)]
    fn from(val: Teie) -> u8 {
        Teie::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum TimctlPincfg {
    #[doc = "Timer pin output disabled."]
    _00 = 0x0,
    #[doc = "Timer pin open drain or bidirectional output enable."]
    _01 = 0x01,
    #[doc = "Timer pin bidirectional output data."]
    _10 = 0x02,
    #[doc = "Timer pin output."]
    _11 = 0x03,
}
impl TimctlPincfg {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> TimctlPincfg {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for TimctlPincfg {
    #[inline(always)]
    fn from(val: u8) -> TimctlPincfg {
        TimctlPincfg::from_bits(val)
    }
}
impl From<TimctlPincfg> for u8 {
    #[inline(always)]
    fn from(val: TimctlPincfg) -> u8 {
        TimctlPincfg::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Timdec {
    #[doc = "Decrement counter on FlexIO clock, Shift clock equals Timer output."]
    _00 = 0x0,
    #[doc = "Decrement counter on Trigger input (both edges), Shift clock equals Timer output."]
    _01 = 0x01,
    #[doc = "Decrement counter on Pin input (both edges), Shift clock equals Pin input."]
    _10 = 0x02,
    #[doc = "Decrement counter on Trigger input (both edges), Shift clock equals Trigger input."]
    _11 = 0x03,
}
impl Timdec {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Timdec {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Timdec {
    #[inline(always)]
    fn from(val: u8) -> Timdec {
        Timdec::from_bits(val)
    }
}
impl From<Timdec> for u8 {
    #[inline(always)]
    fn from(val: Timdec) -> u8 {
        Timdec::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Timdis {
    #[doc = "Timer never disabled."]
    _000 = 0x0,
    #[doc = "Timer disabled on Timer N-1 disable."]
    _001 = 0x01,
    #[doc = "Timer disabled on Timer compare."]
    _010 = 0x02,
    #[doc = "Timer disabled on Timer compare and Trigger Low."]
    _011 = 0x03,
    #[doc = "Timer disabled on Pin rising or falling edge."]
    _100 = 0x04,
    #[doc = "Timer disabled on Pin rising or falling edge provided Trigger is high."]
    _101 = 0x05,
    #[doc = "Timer disabled on Trigger falling edge."]
    _110 = 0x06,
    _RESERVED_7 = 0x07,
}
impl Timdis {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Timdis {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Timdis {
    #[inline(always)]
    fn from(val: u8) -> Timdis {
        Timdis::from_bits(val)
    }
}
impl From<Timdis> for u8 {
    #[inline(always)]
    fn from(val: Timdis) -> u8 {
        Timdis::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Timena {
    #[doc = "Timer always enabled."]
    _000 = 0x0,
    #[doc = "Timer enabled on Timer N-1 enable."]
    _001 = 0x01,
    #[doc = "Timer enabled on Trigger high."]
    _010 = 0x02,
    #[doc = "Timer enabled on Trigger high and Pin high."]
    _011 = 0x03,
    #[doc = "Timer enabled on Pin rising edge."]
    _100 = 0x04,
    #[doc = "Timer enabled on Pin rising edge and Trigger high."]
    _101 = 0x05,
    #[doc = "Timer enabled on Trigger rising edge."]
    _110 = 0x06,
    #[doc = "Timer enabled on Trigger rising or falling edge."]
    _111 = 0x07,
}
impl Timena {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Timena {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Timena {
    #[inline(always)]
    fn from(val: u8) -> Timena {
        Timena::from_bits(val)
    }
}
impl From<Timena> for u8 {
    #[inline(always)]
    fn from(val: Timena) -> u8 {
        Timena::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Timod {
    #[doc = "Timer Disabled."]
    _00 = 0x0,
    #[doc = "Dual 8-bit counters baud/bit mode."]
    _01 = 0x01,
    #[doc = "Dual 8-bit counters PWM mode."]
    _10 = 0x02,
    #[doc = "Single 16-bit counter mode."]
    _11 = 0x03,
}
impl Timod {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Timod {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Timod {
    #[inline(always)]
    fn from(val: u8) -> Timod {
        Timod::from_bits(val)
    }
}
impl From<Timod> for u8 {
    #[inline(always)]
    fn from(val: Timod) -> u8 {
        Timod::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Timout {
    #[doc = "Timer output is logic one when enabled and is not affected by timer reset."]
    _00 = 0x0,
    #[doc = "Timer output is logic zero when enabled and is not affected by timer reset."]
    _01 = 0x01,
    #[doc = "Timer output is logic one when enabled and on timer reset."]
    _10 = 0x02,
    #[doc = "Timer output is logic zero when enabled and on timer reset."]
    _11 = 0x03,
}
impl Timout {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Timout {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Timout {
    #[inline(always)]
    fn from(val: u8) -> Timout {
        Timout::from_bits(val)
    }
}
impl From<Timout> for u8 {
    #[inline(always)]
    fn from(val: Timout) -> u8 {
        Timout::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Timrst {
    #[doc = "Timer never reset."]
    _000 = 0x0,
    _RESERVED_1 = 0x01,
    #[doc = "Timer reset on Timer Pin equal to Timer Output."]
    _010 = 0x02,
    #[doc = "Timer reset on Timer Trigger equal to Timer Output."]
    _011 = 0x03,
    #[doc = "Timer reset on Timer Pin rising edge."]
    _100 = 0x04,
    _RESERVED_5 = 0x05,
    #[doc = "Timer reset on Trigger rising edge."]
    _110 = 0x06,
    #[doc = "Timer reset on Trigger rising or falling edge."]
    _111 = 0x07,
}
impl Timrst {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Timrst {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Timrst {
    #[inline(always)]
    fn from(val: u8) -> Timrst {
        Timrst::from_bits(val)
    }
}
impl From<Timrst> for u8 {
    #[inline(always)]
    fn from(val: Timrst) -> u8 {
        Timrst::to_bits(val)
    }
}
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
pub struct Tsf(u8);
impl Tsf {
    #[doc = "Timer Status Flag is clear."]
    pub const _0: Self = Self(0x0);
    #[doc = "Timer Status Flag is set."]
    pub const _1: Self = Self(0x01);
}
impl Tsf {
    pub const fn from_bits(val: u8) -> Tsf {
        Self(val & 0xff)
    }
    pub const fn to_bits(self) -> u8 {
        self.0
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for Tsf {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        match self.0 {
            0x0 => f.write_str("_0"),
            0x01 => f.write_str("_1"),
            other => core::write!(f, "0x{:02X}", other),
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Tsf {
    fn format(&self, f: defmt::Formatter) {
        match self.0 {
            0x0 => defmt::write!(f, "_0"),
            0x01 => defmt::write!(f, "_1"),
            other => defmt::write!(f, "0x{:02X}", other),
        }
    }
}
impl From<u8> for Tsf {
    #[inline(always)]
    fn from(val: u8) -> Tsf {
        Tsf::from_bits(val)
    }
}
impl From<Tsf> for u8 {
    #[inline(always)]
    fn from(val: Tsf) -> u8 {
        Tsf::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Tstop {
    #[doc = "Stop bit disabled."]
    _00 = 0x0,
    #[doc = "Stop bit is enabled on timer compare."]
    _01 = 0x01,
    #[doc = "Stop bit is enabled on timer disable."]
    _10 = 0x02,
    #[doc = "Stop bit is enabled on timer compare and timer disable."]
    _11 = 0x03,
}
impl Tstop {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Tstop {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Tstop {
    #[inline(always)]
    fn from(val: u8) -> Tstop {
        Tstop::from_bits(val)
    }
}
impl From<Tstop> for u8 {
    #[inline(always)]
    fn from(val: Tstop) -> u8 {
        Tstop::to_bits(val)
    }
}
