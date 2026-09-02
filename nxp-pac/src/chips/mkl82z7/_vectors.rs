unsafe extern "C" {
    fn DMA0_DMA4();
    fn DMA1_DMA5();
    fn DMA2_DMA6();
    fn DMA3_DMA7();
    fn DMA_ERROR();
    fn FLEXIO0();
    fn TPM0();
    fn TPM1();
    fn TPM2();
    fn PIT0();
    fn SPI0();
    fn EMVSIM0();
    fn LPUART0();
    fn LPUART1();
    fn I2C0();
    fn QSPI0();
    fn PORTA();
    fn PORTB();
    fn PORTC();
    fn PORTD();
    fn PORTE();
    fn LLWU();
    fn LTC0();
    fn USB0();
    fn ADC0();
    fn LPTMR0();
    fn RTC_SECONDS();
    fn INTMUX0_0();
    fn INTMUX0_1();
    fn INTMUX0_2();
    fn INTMUX0_3();
}
pub union Vector {
    _handler: unsafe extern "C" fn(),
    _reserved: u32,
}
#[unsafe(link_section = ".vector_table.interrupts")]
#[unsafe(no_mangle)]
pub static __INTERRUPTS: [Vector; 32] = [
    Vector {
        _handler: DMA0_DMA4,
    },
    Vector {
        _handler: DMA1_DMA5,
    },
    Vector {
        _handler: DMA2_DMA6,
    },
    Vector {
        _handler: DMA3_DMA7,
    },
    Vector {
        _handler: DMA_ERROR,
    },
    Vector { _handler: FLEXIO0 },
    Vector { _handler: TPM0 },
    Vector { _handler: TPM1 },
    Vector { _handler: TPM2 },
    Vector { _handler: PIT0 },
    Vector { _handler: SPI0 },
    Vector { _handler: EMVSIM0 },
    Vector { _handler: LPUART0 },
    Vector { _handler: LPUART1 },
    Vector { _handler: I2C0 },
    Vector { _handler: QSPI0 },
    Vector { _reserved: 0 },
    Vector { _handler: PORTA },
    Vector { _handler: PORTB },
    Vector { _handler: PORTC },
    Vector { _handler: PORTD },
    Vector { _handler: PORTE },
    Vector { _handler: LLWU },
    Vector { _handler: LTC0 },
    Vector { _handler: USB0 },
    Vector { _handler: ADC0 },
    Vector { _handler: LPTMR0 },
    Vector {
        _handler: RTC_SECONDS,
    },
    Vector {
        _handler: INTMUX0_0,
    },
    Vector {
        _handler: INTMUX0_1,
    },
    Vector {
        _handler: INTMUX0_2,
    },
    Vector {
        _handler: INTMUX0_3,
    },
];
