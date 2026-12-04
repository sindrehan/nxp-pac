#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Irqc {
    #[doc = "Interrupt Status Flag (ISF) is disabled."]
    _0000 = 0x0,
    #[doc = "ISF flag and DMA request on rising edge."]
    _0001 = 0x01,
    #[doc = "ISF flag and DMA request on falling edge."]
    _0010 = 0x02,
    #[doc = "ISF flag and DMA request on either edge."]
    _0011 = 0x03,
    _RESERVED_4 = 0x04,
    #[doc = "Flag sets on rising edge."]
    _0101 = 0x05,
    #[doc = "Flag sets on falling edge."]
    _0110 = 0x06,
    #[doc = "Flag sets on either edge."]
    _0111 = 0x07,
    #[doc = "ISF flag and Interrupt when logic 0."]
    _1000 = 0x08,
    #[doc = "ISF flag and Interrupt on rising-edge."]
    _1001 = 0x09,
    #[doc = "ISF flag and Interrupt on falling-edge."]
    _1010 = 0x0a,
    #[doc = "ISF flag and Interrupt on either edge."]
    _1011 = 0x0b,
    #[doc = "ISF flag and Interrupt when logic 1."]
    _1100 = 0x0c,
    #[doc = "Enable active high trigger output, flag is disabled. \\[The trigger output goes to the trigger mux, which allows pins to trigger other peripherals (configurable polarity; 1 pin per port; if multiple pins are configured, then they are ORed together to create the trigger)\\]."]
    _1101 = 0x0d,
    #[doc = "Enable active low trigger output, flag is disabled."]
    _1110 = 0x0e,
    _RESERVED_f = 0x0f,
}
impl Irqc {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Irqc {
        unsafe { core::mem::transmute(val & 0x0f) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Irqc {
    #[inline(always)]
    fn from(val: u8) -> Irqc {
        Irqc::from_bits(val)
    }
}
impl From<Irqc> for u8 {
    #[inline(always)]
    fn from(val: Irqc) -> u8 {
        Irqc::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Mux {
    #[doc = "Pin disabled (Alternative 0) (analog)."]
    Mux0 = 0x0,
    #[doc = "Alternative 1 (GPIO)."]
    Mux1 = 0x01,
    #[doc = "Alternative 2 (chip-specific)."]
    Mux2 = 0x02,
    #[doc = "Alternative 3 (chip-specific)."]
    Mux3 = 0x03,
    #[doc = "Alternative 4 (chip-specific)."]
    Mux4 = 0x04,
    #[doc = "Alternative 5 (chip-specific)."]
    Mux5 = 0x05,
    #[doc = "Alternative 6 (chip-specific)."]
    Mux6 = 0x06,
    #[doc = "Alternative 7 (chip-specific)."]
    Mux7 = 0x07,
}
impl Mux {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Mux {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Mux {
    #[inline(always)]
    fn from(val: u8) -> Mux {
        Mux::from_bits(val)
    }
}
impl From<Mux> for u8 {
    #[inline(always)]
    fn from(val: Mux) -> u8 {
        Mux::to_bits(val)
    }
}
