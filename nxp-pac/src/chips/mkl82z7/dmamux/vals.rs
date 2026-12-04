#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Source {
    #[doc = "Disable_Signal."]
    _0 = 0x0,
    #[doc = "Group1FlexIO0_Channel0_Signal."]
    _1 = 0x01,
    #[doc = "Group1FlexIO0_Channel1_Signal."]
    _2 = 0x02,
    #[doc = "Group1FlexIO0_Channel2_Signal."]
    _3 = 0x03,
    #[doc = "Group1FlexIO0_Channel3_Signal."]
    _4 = 0x04,
    #[doc = "Group1FlexIO0_Channel4_Signal."]
    _5 = 0x05,
    #[doc = "Group1FlexIO0_Channel5_Signal."]
    _6 = 0x06,
    #[doc = "Group1FlexIO0_Channel6_Signal."]
    _7 = 0x07,
    #[doc = "Group1FlexIO0_Channel7_Signal."]
    _8 = 0x08,
    #[doc = "I2C0_Signal."]
    _9 = 0x09,
    #[doc = "I2C1_Signal."]
    _10 = 0x0a,
    _RESERVED_b = 0x0b,
    _RESERVED_c = 0x0c,
    _RESERVED_d = 0x0d,
    _RESERVED_e = 0x0e,
    #[doc = "LPUART0_Rx_Signal."]
    _15 = 0x0f,
    #[doc = "LPUART0_Tx_Signal."]
    _16 = 0x10,
    #[doc = "LPUART1_Rx_Signal."]
    _17 = 0x11,
    #[doc = "LPUART1_Tx_Signal."]
    _18 = 0x12,
    #[doc = "LPUART2_Rx_Signal."]
    _19 = 0x13,
    #[doc = "LPUART2_Tx_Signal."]
    _20 = 0x14,
    #[doc = "SPI0_Rx_Signal."]
    _21 = 0x15,
    #[doc = "SPI0_Tx_Signal."]
    _22 = 0x16,
    #[doc = "SPI1_Rx_Signal."]
    _23 = 0x17,
    #[doc = "SPI1_Tx_Signal."]
    _24 = 0x18,
    #[doc = "Group1QSPI0_Rx_Signal."]
    _25 = 0x19,
    #[doc = "Group1QSPI0_Tx_Signal."]
    _26 = 0x1a,
    #[doc = "TPM0_Channel0_Signal."]
    _27 = 0x1b,
    #[doc = "TPM0_Channel1_Signal."]
    _28 = 0x1c,
    #[doc = "TPM0_Channel2_Signal."]
    _29 = 0x1d,
    #[doc = "TPM0_Channel3_Signal."]
    _30 = 0x1e,
    #[doc = "TPM0_Channel4_Signal."]
    _31 = 0x1f,
    #[doc = "TPM0_Channel5_Signal."]
    _32 = 0x20,
    _RESERVED_21 = 0x21,
    _RESERVED_22 = 0x22,
    #[doc = "TPM0_Overflow_Signal."]
    _35 = 0x23,
    #[doc = "TPM1_Channel0_Signal."]
    _36 = 0x24,
    #[doc = "TPM1_Channel1_Signal."]
    _37 = 0x25,
    #[doc = "TPM1_Overflow_Signal."]
    _38 = 0x26,
    #[doc = "TPM2_Channel0_Signal."]
    _39 = 0x27,
    #[doc = "TPM2_Channel1_Signal."]
    _40 = 0x28,
    #[doc = "TPM2_Overflow_Signal."]
    _41 = 0x29,
    #[doc = "TSI0_Signal."]
    _42 = 0x2a,
    #[doc = "Group1EMVSIM0_Rx_Signal."]
    _43 = 0x2b,
    #[doc = "Group1EMVSIM0_Tx_Signal."]
    _44 = 0x2c,
    #[doc = "Group1EMVSIM1_Rx_Signal."]
    _45 = 0x2d,
    #[doc = "Group1EMVSIM1_Tx_Signal."]
    _46 = 0x2e,
    #[doc = "PortA_Signal."]
    _47 = 0x2f,
    #[doc = "PortB_Signal."]
    _48 = 0x30,
    #[doc = "PortC_Signal."]
    _49 = 0x31,
    #[doc = "PortD_Signal."]
    _50 = 0x32,
    #[doc = "PortE_Signal."]
    _51 = 0x33,
    #[doc = "ADC0_Signal."]
    _52 = 0x34,
    _RESERVED_35 = 0x35,
    #[doc = "DAC0_Signal."]
    _54 = 0x36,
    #[doc = "LTC0_PKHA_Signal."]
    _55 = 0x37,
    #[doc = "CMP0_Signal."]
    _56 = 0x38,
    _RESERVED_39 = 0x39,
    #[doc = "LTC0_Input_FIFO_Signal."]
    _58 = 0x3a,
    #[doc = "LTC0_Output_FIFO_Signal."]
    _59 = 0x3b,
    #[doc = "AlwaysOn60_Signal."]
    _60 = 0x3c,
    #[doc = "AlwaysOn61_Signal."]
    _61 = 0x3d,
    #[doc = "AlwaysOn62_Signal."]
    _62 = 0x3e,
    #[doc = "AlwaysOn63_Signal."]
    _63 = 0x3f,
}
impl Source {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Source {
        unsafe { core::mem::transmute(val & 0x3f) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Source {
    #[inline(always)]
    fn from(val: u8) -> Source {
        Source::from_bits(val)
    }
}
impl From<Source> for u8 {
    #[inline(always)]
    fn from(val: Source) -> u8 {
        Source::to_bits(val)
    }
}
