use crate::metadata::*;
pub const METADATA: Metadata = Metadata {
    name: "MKL82Z7",
    pins: PINS,
    peripherals: PERIPHERALS,
    interrupts: INTERRUPTS,
};
pub const PINS: &[Pin] = &[
    Pin {
        name: "PTA0",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTA1",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTA2",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTA3",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTA4",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTA5",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTA10",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTA11",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTA12",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTA13",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTA14",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTA15",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTA16",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTA17",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTA18",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTA19",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTA29",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTB0",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTB1",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTB2",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTB3",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTB4",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTB5",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTB6",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTB7",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTB8",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTB9",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTB10",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTB11",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTB16",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTB17",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTB18",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTB19",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTB20",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTB21",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTB22",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTB23",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTC0",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTC1",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTC2",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTC3",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTC4",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTC5",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTC6",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTC7",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTC8",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTC9",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTC10",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTC11",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTC12",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTC13",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTC14",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTC15",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTC16",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTC17",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTC18",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTC19",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTD0",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTD1",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTD2",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTD3",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTD4",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTD5",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTD6",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTD7",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTD8",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTD9",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTD10",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTD11",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTD12",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTD13",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTD14",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTD15",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTE0",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTE1",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTE2",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTE3",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTE4",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTE5",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTE6",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTE7",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTE8",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTE9",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTE10",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "PTE11",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "ADC0_DM0",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "ADC0_DM1",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "ADC0_DP0",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "ADC0_DP1",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "DAC0_OUT",
        iomuxc: None,
        feature: None,
    },
    Pin {
        name: "VREF_OUT",
        iomuxc: None,
        feature: None,
    },
];
pub const PERIPHERALS: &[Peripheral] = &[
    Peripheral {
        name: "DMA",
        address: 0x40008000,
        driver_name: "",
        signals: &[
            Signal {
                name: "0",
                pins: &[],
                iomuxc_daisy: None,
            },
            Signal {
                name: "1",
                pins: &[],
                iomuxc_daisy: None,
            },
            Signal {
                name: "2",
                pins: &[],
                iomuxc_daisy: None,
            },
            Signal {
                name: "3",
                pins: &[],
                iomuxc_daisy: None,
            },
            Signal {
                name: "4",
                pins: &[],
                iomuxc_daisy: None,
            },
            Signal {
                name: "5",
                pins: &[],
                iomuxc_daisy: None,
            },
            Signal {
                name: "6",
                pins: &[],
                iomuxc_daisy: None,
            },
            Signal {
                name: "7",
                pins: &[],
                iomuxc_daisy: None,
            },
        ],
        flexcomm: None,
        dma_muxing: &[],
        gate: Some(Gate {
            enable: "scgc7",
            reset: None,
            config: None,
            bit: "dma",
        }),
    },
    Peripheral {
        name: "DMAMUX",
        address: 0x40021000,
        driver_name: "",
        signals: &[],
        flexcomm: None,
        dma_muxing: &[],
        gate: Some(Gate {
            enable: "scgc6",
            reset: None,
            config: None,
            bit: "dmachmux",
        }),
    },
    Peripheral {
        name: "INTMUX0",
        address: 0x40024000,
        driver_name: "",
        signals: &[],
        flexcomm: None,
        dma_muxing: &[],
        gate: Some(Gate {
            enable: "scgc6",
            reset: None,
            config: None,
            bit: "intmux0",
        }),
    },
    Peripheral {
        name: "MPU",
        address: 0x4000D000,
        driver_name: "",
        signals: &[],
        flexcomm: None,
        dma_muxing: &[],
        gate: Some(Gate {
            enable: "scgc7",
            reset: None,
            config: None,
            bit: "mpu",
        }),
    },
    Peripheral {
        name: "FTFA",
        address: 0x40020000,
        driver_name: "",
        signals: &[],
        flexcomm: None,
        dma_muxing: &[],
        gate: Some(Gate {
            enable: "scgc6",
            reset: None,
            config: None,
            bit: "nvm",
        }),
    },
    Peripheral {
        name: "TRNG0",
        address: 0x40025000,
        driver_name: "",
        signals: &[],
        flexcomm: None,
        dma_muxing: &[],
        gate: Some(Gate {
            enable: "scgc6",
            reset: None,
            config: None,
            bit: "trng",
        }),
    },
    Peripheral {
        name: "LTC0",
        address: 0x40051000,
        driver_name: "",
        signals: &[],
        flexcomm: None,
        dma_muxing: &[
            DmaMux {
                signal: "LTC0PKHA",
                mux: "DMAMUX",
                request: 55,
            },
            DmaMux {
                signal: "LTC0InputFIFO",
                mux: "DMAMUX",
                request: 58,
            },
            DmaMux {
                signal: "LTC0OutputFIFO",
                mux: "DMAMUX",
                request: 59,
            },
        ],
        gate: Some(Gate {
            enable: "scgc5",
            reset: None,
            config: None,
            bit: "ltc",
        }),
    },
    Peripheral {
        name: "CRC",
        address: 0x40032000,
        driver_name: "",
        signals: &[],
        flexcomm: None,
        dma_muxing: &[],
        gate: Some(Gate {
            enable: "scgc6",
            reset: None,
            config: None,
            bit: "crc",
        }),
    },
    Peripheral {
        name: "PIT0",
        address: 0x40037000,
        driver_name: "",
        signals: &[],
        flexcomm: None,
        dma_muxing: &[],
        gate: Some(Gate {
            enable: "scgc6",
            reset: None,
            config: None,
            bit: "pit0",
        }),
    },
    Peripheral {
        name: "TPM0",
        address: 0x40038000,
        driver_name: "",
        signals: &[
            Signal {
                name: "CH0",
                pins: &[
                    SignalPin {
                        pin: "PTA3",
                        alt: 3u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTC1",
                        alt: 4u8,
                        iomuxc_daisy: None,
                    },
                ],
                iomuxc_daisy: None,
            },
            Signal {
                name: "CH1",
                pins: &[
                    SignalPin {
                        pin: "PTA4",
                        alt: 3u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTC2",
                        alt: 4u8,
                        iomuxc_daisy: None,
                    },
                ],
                iomuxc_daisy: None,
            },
            Signal {
                name: "CH2",
                pins: &[
                    SignalPin {
                        pin: "PTA5",
                        alt: 3u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTC3",
                        alt: 4u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTC5",
                        alt: 7u8,
                        iomuxc_daisy: None,
                    },
                ],
                iomuxc_daisy: None,
            },
            Signal {
                name: "CH3",
                pins: &[SignalPin {
                    pin: "PTC4",
                    alt: 4u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "CH4",
                pins: &[SignalPin {
                    pin: "PTD4",
                    alt: 4u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "CH5",
                pins: &[
                    SignalPin {
                        pin: "PTA0",
                        alt: 3u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTD5",
                        alt: 4u8,
                        iomuxc_daisy: None,
                    },
                ],
                iomuxc_daisy: None,
            },
            Signal {
                name: "CLKIN0",
                pins: &[
                    SignalPin {
                        pin: "PTA18",
                        alt: 4u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTB16",
                        alt: 4u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTC12",
                        alt: 4u8,
                        iomuxc_daisy: None,
                    },
                ],
                iomuxc_daisy: None,
            },
            Signal {
                name: "CLKIN1",
                pins: &[
                    SignalPin {
                        pin: "PTA19",
                        alt: 4u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTB17",
                        alt: 4u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTC13",
                        alt: 4u8,
                        iomuxc_daisy: None,
                    },
                ],
                iomuxc_daisy: None,
            },
        ],
        flexcomm: None,
        dma_muxing: &[
            DmaMux {
                signal: "TPM0Channel0",
                mux: "DMAMUX",
                request: 27,
            },
            DmaMux {
                signal: "TPM0Channel1",
                mux: "DMAMUX",
                request: 28,
            },
            DmaMux {
                signal: "TPM0Channel2",
                mux: "DMAMUX",
                request: 29,
            },
            DmaMux {
                signal: "TPM0Channel3",
                mux: "DMAMUX",
                request: 30,
            },
            DmaMux {
                signal: "TPM0Channel4",
                mux: "DMAMUX",
                request: 31,
            },
            DmaMux {
                signal: "TPM0Channel5",
                mux: "DMAMUX",
                request: 32,
            },
            DmaMux {
                signal: "TPM0Overflow",
                mux: "DMAMUX",
                request: 35,
            },
        ],
        gate: Some(Gate {
            enable: "scgc6",
            reset: None,
            config: None,
            bit: "tpm0",
        }),
    },
    Peripheral {
        name: "TPM1",
        address: 0x40039000,
        driver_name: "",
        signals: &[
            Signal {
                name: "CH0",
                pins: &[
                    SignalPin {
                        pin: "PTA12",
                        alt: 3u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTB0",
                        alt: 3u8,
                        iomuxc_daisy: None,
                    },
                ],
                iomuxc_daisy: None,
            },
            Signal {
                name: "CH1",
                pins: &[
                    SignalPin {
                        pin: "PTA13",
                        alt: 3u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTB1",
                        alt: 3u8,
                        iomuxc_daisy: None,
                    },
                ],
                iomuxc_daisy: None,
            },
            Signal {
                name: "CLKIN0",
                pins: &[
                    SignalPin {
                        pin: "PTA18",
                        alt: 4u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTB16",
                        alt: 4u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTC12",
                        alt: 4u8,
                        iomuxc_daisy: None,
                    },
                ],
                iomuxc_daisy: None,
            },
            Signal {
                name: "CLKIN1",
                pins: &[
                    SignalPin {
                        pin: "PTA19",
                        alt: 4u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTB17",
                        alt: 4u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTC13",
                        alt: 4u8,
                        iomuxc_daisy: None,
                    },
                ],
                iomuxc_daisy: None,
            },
        ],
        flexcomm: None,
        dma_muxing: &[
            DmaMux {
                signal: "TPM1Channel0",
                mux: "DMAMUX",
                request: 36,
            },
            DmaMux {
                signal: "TPM1Channel1",
                mux: "DMAMUX",
                request: 37,
            },
            DmaMux {
                signal: "TPM1Overflow",
                mux: "DMAMUX",
                request: 38,
            },
        ],
        gate: Some(Gate {
            enable: "scgc6",
            reset: None,
            config: None,
            bit: "tpm1",
        }),
    },
    Peripheral {
        name: "TPM2",
        address: 0x4003A000,
        driver_name: "",
        signals: &[
            Signal {
                name: "CH0",
                pins: &[
                    SignalPin {
                        pin: "PTA10",
                        alt: 3u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTB18",
                        alt: 3u8,
                        iomuxc_daisy: None,
                    },
                ],
                iomuxc_daisy: None,
            },
            Signal {
                name: "CH1",
                pins: &[
                    SignalPin {
                        pin: "PTA11",
                        alt: 3u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTB19",
                        alt: 3u8,
                        iomuxc_daisy: None,
                    },
                ],
                iomuxc_daisy: None,
            },
            Signal {
                name: "CLKIN0",
                pins: &[
                    SignalPin {
                        pin: "PTA18",
                        alt: 4u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTB16",
                        alt: 4u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTC12",
                        alt: 4u8,
                        iomuxc_daisy: None,
                    },
                ],
                iomuxc_daisy: None,
            },
            Signal {
                name: "CLKIN1",
                pins: &[
                    SignalPin {
                        pin: "PTA19",
                        alt: 4u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTB17",
                        alt: 4u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTC13",
                        alt: 4u8,
                        iomuxc_daisy: None,
                    },
                ],
                iomuxc_daisy: None,
            },
        ],
        flexcomm: None,
        dma_muxing: &[
            DmaMux {
                signal: "TPM2Channel0",
                mux: "DMAMUX",
                request: 39,
            },
            DmaMux {
                signal: "TPM2Channel1",
                mux: "DMAMUX",
                request: 40,
            },
            DmaMux {
                signal: "TPM2Overflow",
                mux: "DMAMUX",
                request: 41,
            },
        ],
        gate: Some(Gate {
            enable: "scgc6",
            reset: None,
            config: None,
            bit: "tpm2",
        }),
    },
    Peripheral {
        name: "LPTMR0",
        address: 0x40040000,
        driver_name: "",
        signals: &[
            Signal {
                name: "ALT1",
                pins: &[SignalPin {
                    pin: "PTA19",
                    alt: 6u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "ALT2",
                pins: &[SignalPin {
                    pin: "PTC5",
                    alt: 3u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
        ],
        flexcomm: None,
        dma_muxing: &[],
        gate: Some(Gate {
            enable: "scgc5",
            reset: None,
            config: None,
            bit: "lptmr0",
        }),
    },
    Peripheral {
        name: "LPTMR1",
        address: 0x40044000,
        driver_name: "",
        signals: &[
            Signal {
                name: "ALT1",
                pins: &[SignalPin {
                    pin: "PTA19",
                    alt: 6u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "ALT2",
                pins: &[SignalPin {
                    pin: "PTC5",
                    alt: 3u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
        ],
        flexcomm: None,
        dma_muxing: &[],
        gate: Some(Gate {
            enable: "scgc5",
            reset: None,
            config: None,
            bit: "lptmr1",
        }),
    },
    Peripheral {
        name: "RTC",
        address: 0x4003D000,
        driver_name: "",
        signals: &[Signal {
            name: "CLKOUT",
            pins: &[SignalPin {
                pin: "PTE0",
                alt: 7u8,
                iomuxc_daisy: None,
            }],
            iomuxc_daisy: None,
        }],
        flexcomm: None,
        dma_muxing: &[],
        gate: Some(Gate {
            enable: "scgc6",
            reset: None,
            config: None,
            bit: "rtc",
        }),
    },
    Peripheral {
        name: "WDOG",
        address: 0x40052000,
        driver_name: "",
        signals: &[],
        flexcomm: None,
        dma_muxing: &[],
        gate: None,
    },
    Peripheral {
        name: "EWM",
        address: 0x40061000,
        driver_name: "",
        signals: &[
            Signal {
                name: "IN",
                pins: &[
                    SignalPin {
                        pin: "PTB16",
                        alt: 6u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTD4",
                        alt: 6u8,
                        iomuxc_daisy: None,
                    },
                ],
                iomuxc_daisy: None,
            },
            Signal {
                name: "OUT_B",
                pins: &[
                    SignalPin {
                        pin: "PTB17",
                        alt: 6u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTD5",
                        alt: 6u8,
                        iomuxc_daisy: None,
                    },
                ],
                iomuxc_daisy: None,
            },
        ],
        flexcomm: None,
        dma_muxing: &[],
        gate: Some(Gate {
            enable: "scgc4",
            reset: None,
            config: None,
            bit: "ewm",
        }),
    },
    Peripheral {
        name: "ADC0",
        address: 0x4003B000,
        driver_name: "",
        signals: &[
            Signal {
                name: "DM0",
                pins: &[SignalPin {
                    pin: "ADC0_DM0",
                    alt: 0u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "DM1",
                pins: &[SignalPin {
                    pin: "ADC0_DM1",
                    alt: 0u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "DP0",
                pins: &[SignalPin {
                    pin: "ADC0_DP0",
                    alt: 0u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "DP1",
                pins: &[SignalPin {
                    pin: "ADC0_DP1",
                    alt: 0u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "EXTRG_IN",
                pins: &[
                    SignalPin {
                        pin: "PTC0",
                        alt: 3u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTC6",
                        alt: 3u8,
                        iomuxc_daisy: None,
                    },
                ],
                iomuxc_daisy: None,
            },
            Signal {
                name: "SE4B",
                pins: &[SignalPin {
                    pin: "PTC2",
                    alt: 0u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "SE5B",
                pins: &[SignalPin {
                    pin: "PTD1",
                    alt: 0u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "SE6B",
                pins: &[SignalPin {
                    pin: "PTD5",
                    alt: 0u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "SE7B",
                pins: &[SignalPin {
                    pin: "PTD6",
                    alt: 0u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "SE8",
                pins: &[SignalPin {
                    pin: "PTB0",
                    alt: 0u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "SE9",
                pins: &[SignalPin {
                    pin: "PTB1",
                    alt: 0u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "SE12",
                pins: &[SignalPin {
                    pin: "PTB2",
                    alt: 0u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "SE13",
                pins: &[SignalPin {
                    pin: "PTB3",
                    alt: 0u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "SE14",
                pins: &[SignalPin {
                    pin: "PTC0",
                    alt: 0u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "SE15",
                pins: &[SignalPin {
                    pin: "PTC1",
                    alt: 0u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "SE22",
                pins: &[SignalPin {
                    pin: "VREF_OUT",
                    alt: 0u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "SE23",
                pins: &[SignalPin {
                    pin: "DAC0_OUT",
                    alt: 0u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
        ],
        flexcomm: None,
        dma_muxing: &[DmaMux {
            signal: "ADC0",
            mux: "DMAMUX",
            request: 52,
        }],
        gate: Some(Gate {
            enable: "scgc6",
            reset: None,
            config: None,
            bit: "adc0",
        }),
    },
    Peripheral {
        name: "DAC0",
        address: 0x4003F000,
        driver_name: "",
        signals: &[Signal {
            name: "OUT",
            pins: &[SignalPin {
                pin: "DAC0_OUT",
                alt: 0u8,
                iomuxc_daisy: None,
            }],
            iomuxc_daisy: None,
        }],
        flexcomm: None,
        dma_muxing: &[DmaMux {
            signal: "DAC0",
            mux: "DMAMUX",
            request: 54,
        }],
        gate: Some(Gate {
            enable: "scgc6",
            reset: None,
            config: None,
            bit: "dac0",
        }),
    },
    Peripheral {
        name: "CMP0",
        address: 0x40073000,
        driver_name: "",
        signals: &[
            Signal {
                name: "IN0",
                pins: &[SignalPin {
                    pin: "PTC6",
                    alt: 0u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "IN1",
                pins: &[SignalPin {
                    pin: "PTC7",
                    alt: 0u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "IN2",
                pins: &[SignalPin {
                    pin: "PTC8",
                    alt: 0u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "IN3",
                pins: &[SignalPin {
                    pin: "PTC9",
                    alt: 0u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "IN5",
                pins: &[SignalPin {
                    pin: "VREF_OUT",
                    alt: 0u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "OUT",
                pins: &[
                    SignalPin {
                        pin: "PTB20",
                        alt: 6u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTC5",
                        alt: 6u8,
                        iomuxc_daisy: None,
                    },
                ],
                iomuxc_daisy: None,
            },
        ],
        flexcomm: None,
        dma_muxing: &[DmaMux {
            signal: "CMP0",
            mux: "DMAMUX",
            request: 56,
        }],
        gate: Some(Gate {
            enable: "scgc4",
            reset: None,
            config: None,
            bit: "cmp",
        }),
    },
    Peripheral {
        name: "VREF",
        address: 0x40074000,
        driver_name: "",
        signals: &[Signal {
            name: "OUT",
            pins: &[SignalPin {
                pin: "VREF_OUT",
                alt: 0u8,
                iomuxc_daisy: None,
            }],
            iomuxc_daisy: None,
        }],
        flexcomm: None,
        dma_muxing: &[],
        gate: Some(Gate {
            enable: "scgc4",
            reset: None,
            config: None,
            bit: "vref",
        }),
    },
    Peripheral {
        name: "TSI0",
        address: 0x40045000,
        driver_name: "",
        signals: &[
            Signal {
                name: "CH0",
                pins: &[SignalPin {
                    pin: "PTB0",
                    alt: 0u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "CH1",
                pins: &[SignalPin {
                    pin: "PTA0",
                    alt: 0u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "CH2",
                pins: &[SignalPin {
                    pin: "PTA1",
                    alt: 0u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "CH3",
                pins: &[SignalPin {
                    pin: "PTA2",
                    alt: 0u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "CH4",
                pins: &[SignalPin {
                    pin: "PTA3",
                    alt: 0u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "CH5",
                pins: &[SignalPin {
                    pin: "PTA4",
                    alt: 0u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "CH6",
                pins: &[SignalPin {
                    pin: "PTB1",
                    alt: 0u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "CH7",
                pins: &[SignalPin {
                    pin: "PTB2",
                    alt: 0u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "CH8",
                pins: &[SignalPin {
                    pin: "PTB3",
                    alt: 0u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "CH9",
                pins: &[SignalPin {
                    pin: "PTB16",
                    alt: 0u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "CH10",
                pins: &[SignalPin {
                    pin: "PTB17",
                    alt: 0u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "CH11",
                pins: &[SignalPin {
                    pin: "PTB18",
                    alt: 0u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "CH12",
                pins: &[SignalPin {
                    pin: "PTB19",
                    alt: 0u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "CH13",
                pins: &[SignalPin {
                    pin: "PTC0",
                    alt: 0u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "CH14",
                pins: &[SignalPin {
                    pin: "PTC1",
                    alt: 0u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "CH15",
                pins: &[SignalPin {
                    pin: "PTC2",
                    alt: 0u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
        ],
        flexcomm: None,
        dma_muxing: &[DmaMux {
            signal: "TSI0",
            mux: "DMAMUX",
            request: 42,
        }],
        gate: Some(Gate {
            enable: "scgc5",
            reset: None,
            config: None,
            bit: "tsi",
        }),
    },
    Peripheral {
        name: "SPI0",
        address: 0x4002C000,
        driver_name: "",
        signals: &[
            Signal {
                name: "PCS0",
                pins: &[
                    SignalPin {
                        pin: "PTA14",
                        alt: 2u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTC4",
                        alt: 2u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTD0",
                        alt: 2u8,
                        iomuxc_daisy: None,
                    },
                ],
                iomuxc_daisy: None,
            },
            Signal {
                name: "PCS1",
                pins: &[
                    SignalPin {
                        pin: "PTC3",
                        alt: 2u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTD4",
                        alt: 2u8,
                        iomuxc_daisy: None,
                    },
                ],
                iomuxc_daisy: None,
            },
            Signal {
                name: "PCS2",
                pins: &[
                    SignalPin {
                        pin: "PTC2",
                        alt: 2u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTD5",
                        alt: 2u8,
                        iomuxc_daisy: None,
                    },
                ],
                iomuxc_daisy: None,
            },
            Signal {
                name: "PCS3",
                pins: &[
                    SignalPin {
                        pin: "PTC1",
                        alt: 2u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTD6",
                        alt: 2u8,
                        iomuxc_daisy: None,
                    },
                ],
                iomuxc_daisy: None,
            },
            Signal {
                name: "PCS4",
                pins: &[SignalPin {
                    pin: "PTC0",
                    alt: 2u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "PCS5",
                pins: &[SignalPin {
                    pin: "PTB23",
                    alt: 3u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "SCK",
                pins: &[
                    SignalPin {
                        pin: "PTA15",
                        alt: 2u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTC5",
                        alt: 2u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTD1",
                        alt: 2u8,
                        iomuxc_daisy: None,
                    },
                ],
                iomuxc_daisy: None,
            },
            Signal {
                name: "SIN",
                pins: &[
                    SignalPin {
                        pin: "PTA17",
                        alt: 2u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTC7",
                        alt: 2u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTD3",
                        alt: 2u8,
                        iomuxc_daisy: None,
                    },
                ],
                iomuxc_daisy: None,
            },
            Signal {
                name: "SOUT",
                pins: &[
                    SignalPin {
                        pin: "PTA16",
                        alt: 2u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTC6",
                        alt: 2u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTD2",
                        alt: 2u8,
                        iomuxc_daisy: None,
                    },
                ],
                iomuxc_daisy: None,
            },
        ],
        flexcomm: None,
        dma_muxing: &[
            DmaMux {
                signal: "SPI0Rx",
                mux: "DMAMUX",
                request: 21,
            },
            DmaMux {
                signal: "SPI0Tx",
                mux: "DMAMUX",
                request: 22,
            },
        ],
        gate: Some(Gate {
            enable: "scgc6",
            reset: None,
            config: None,
            bit: "spi0",
        }),
    },
    Peripheral {
        name: "SPI1",
        address: 0x4002D000,
        driver_name: "",
        signals: &[
            Signal {
                name: "PCS0",
                pins: &[
                    SignalPin {
                        pin: "PTE5",
                        alt: 2u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTB10",
                        alt: 2u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTD4",
                        alt: 7u8,
                        iomuxc_daisy: None,
                    },
                ],
                iomuxc_daisy: None,
            },
            Signal {
                name: "PCS1",
                pins: &[
                    SignalPin {
                        pin: "PTE0",
                        alt: 2u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTB9",
                        alt: 2u8,
                        iomuxc_daisy: None,
                    },
                ],
                iomuxc_daisy: None,
            },
            Signal {
                name: "PCS2",
                pins: &[SignalPin {
                    pin: "PTE3",
                    alt: 2u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "PCS3",
                pins: &[SignalPin {
                    pin: "PTE6",
                    alt: 2u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "SCK",
                pins: &[
                    SignalPin {
                        pin: "PTE1",
                        alt: 2u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTE2",
                        alt: 7u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTB11",
                        alt: 2u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTD5",
                        alt: 7u8,
                        iomuxc_daisy: None,
                    },
                ],
                iomuxc_daisy: None,
            },
            Signal {
                name: "SIN",
                pins: &[
                    SignalPin {
                        pin: "PTE1",
                        alt: 7u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTE4",
                        alt: 2u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTB17",
                        alt: 2u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTD7",
                        alt: 7u8,
                        iomuxc_daisy: None,
                    },
                ],
                iomuxc_daisy: None,
            },
            Signal {
                name: "SOUT",
                pins: &[
                    SignalPin {
                        pin: "PTE2",
                        alt: 2u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTE3",
                        alt: 7u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTB16",
                        alt: 2u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTD6",
                        alt: 7u8,
                        iomuxc_daisy: None,
                    },
                ],
                iomuxc_daisy: None,
            },
        ],
        flexcomm: None,
        dma_muxing: &[
            DmaMux {
                signal: "SPI1Rx",
                mux: "DMAMUX",
                request: 23,
            },
            DmaMux {
                signal: "SPI1Tx",
                mux: "DMAMUX",
                request: 24,
            },
        ],
        gate: Some(Gate {
            enable: "scgc6",
            reset: None,
            config: None,
            bit: "spi1",
        }),
    },
    Peripheral {
        name: "I2C0",
        address: 0x40066000,
        driver_name: "",
        signals: &[
            Signal {
                name: "SCL",
                pins: &[
                    SignalPin {
                        pin: "PTB0",
                        alt: 2u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTB2",
                        alt: 2u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTD2",
                        alt: 7u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTD8",
                        alt: 2u8,
                        iomuxc_daisy: None,
                    },
                ],
                iomuxc_daisy: None,
            },
            Signal {
                name: "SDA",
                pins: &[
                    SignalPin {
                        pin: "PTB1",
                        alt: 2u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTB3",
                        alt: 2u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTD3",
                        alt: 7u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTD9",
                        alt: 2u8,
                        iomuxc_daisy: None,
                    },
                ],
                iomuxc_daisy: None,
            },
        ],
        flexcomm: None,
        dma_muxing: &[DmaMux {
            signal: "I2C0",
            mux: "DMAMUX",
            request: 9,
        }],
        gate: Some(Gate {
            enable: "scgc4",
            reset: None,
            config: None,
            bit: "i2c0",
        }),
    },
    Peripheral {
        name: "I2C1",
        address: 0x40067000,
        driver_name: "",
        signals: &[
            Signal {
                name: "SCL",
                pins: &[
                    SignalPin {
                        pin: "PTE1",
                        alt: 6u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTC10",
                        alt: 2u8,
                        iomuxc_daisy: None,
                    },
                ],
                iomuxc_daisy: None,
            },
            Signal {
                name: "SDA",
                pins: &[
                    SignalPin {
                        pin: "PTE0",
                        alt: 6u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTC11",
                        alt: 2u8,
                        iomuxc_daisy: None,
                    },
                ],
                iomuxc_daisy: None,
            },
        ],
        flexcomm: None,
        dma_muxing: &[DmaMux {
            signal: "I2C1",
            mux: "DMAMUX",
            request: 10,
        }],
        gate: Some(Gate {
            enable: "scgc4",
            reset: None,
            config: None,
            bit: "i2c1",
        }),
    },
    Peripheral {
        name: "LPUART0",
        address: 0x40054000,
        driver_name: "",
        signals: &[
            Signal {
                name: "CTS_B",
                pins: &[
                    SignalPin {
                        pin: "PTA0",
                        alt: 2u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTA16",
                        alt: 3u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTB3",
                        alt: 3u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTD5",
                        alt: 3u8,
                        iomuxc_daisy: None,
                    },
                ],
                iomuxc_daisy: None,
            },
            Signal {
                name: "RTS_B",
                pins: &[
                    SignalPin {
                        pin: "PTA3",
                        alt: 2u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTA17",
                        alt: 3u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTB2",
                        alt: 3u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTD4",
                        alt: 3u8,
                        iomuxc_daisy: None,
                    },
                ],
                iomuxc_daisy: None,
            },
            Signal {
                name: "RX",
                pins: &[
                    SignalPin {
                        pin: "PTA1",
                        alt: 2u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTA15",
                        alt: 3u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTB16",
                        alt: 3u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTD6",
                        alt: 3u8,
                        iomuxc_daisy: None,
                    },
                ],
                iomuxc_daisy: None,
            },
            Signal {
                name: "TX",
                pins: &[
                    SignalPin {
                        pin: "PTA2",
                        alt: 2u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTA14",
                        alt: 3u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTB17",
                        alt: 3u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTD7",
                        alt: 3u8,
                        iomuxc_daisy: None,
                    },
                ],
                iomuxc_daisy: None,
            },
        ],
        flexcomm: None,
        dma_muxing: &[
            DmaMux {
                signal: "LPUART0Rx",
                mux: "DMAMUX",
                request: 15,
            },
            DmaMux {
                signal: "LPUART0Tx",
                mux: "DMAMUX",
                request: 16,
            },
        ],
        gate: Some(Gate {
            enable: "scgc5",
            reset: None,
            config: None,
            bit: "lpuart0",
        }),
    },
    Peripheral {
        name: "LPUART1",
        address: 0x40055000,
        driver_name: "",
        signals: &[
            Signal {
                name: "CTS_B",
                pins: &[
                    SignalPin {
                        pin: "PTE2",
                        alt: 3u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTC2",
                        alt: 3u8,
                        iomuxc_daisy: None,
                    },
                ],
                iomuxc_daisy: None,
            },
            Signal {
                name: "RTS_B",
                pins: &[
                    SignalPin {
                        pin: "PTE3",
                        alt: 3u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTC1",
                        alt: 3u8,
                        iomuxc_daisy: None,
                    },
                ],
                iomuxc_daisy: None,
            },
            Signal {
                name: "RX",
                pins: &[
                    SignalPin {
                        pin: "PTE1",
                        alt: 3u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTC3",
                        alt: 3u8,
                        iomuxc_daisy: None,
                    },
                ],
                iomuxc_daisy: None,
            },
            Signal {
                name: "TX",
                pins: &[
                    SignalPin {
                        pin: "PTE0",
                        alt: 3u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTC4",
                        alt: 3u8,
                        iomuxc_daisy: None,
                    },
                ],
                iomuxc_daisy: None,
            },
        ],
        flexcomm: None,
        dma_muxing: &[
            DmaMux {
                signal: "LPUART1Rx",
                mux: "DMAMUX",
                request: 17,
            },
            DmaMux {
                signal: "LPUART1Tx",
                mux: "DMAMUX",
                request: 18,
            },
        ],
        gate: Some(Gate {
            enable: "scgc5",
            reset: None,
            config: None,
            bit: "lpuart1",
        }),
    },
    Peripheral {
        name: "LPUART2",
        address: 0x40056000,
        driver_name: "",
        signals: &[
            Signal {
                name: "CTS_B",
                pins: &[SignalPin {
                    pin: "PTD1",
                    alt: 3u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "RTS_B",
                pins: &[SignalPin {
                    pin: "PTD0",
                    alt: 3u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "RX",
                pins: &[SignalPin {
                    pin: "PTD2",
                    alt: 3u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "TX",
                pins: &[SignalPin {
                    pin: "PTD3",
                    alt: 3u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
        ],
        flexcomm: None,
        dma_muxing: &[
            DmaMux {
                signal: "LPUART2Rx",
                mux: "DMAMUX",
                request: 19,
            },
            DmaMux {
                signal: "LPUART2Tx",
                mux: "DMAMUX",
                request: 20,
            },
        ],
        gate: Some(Gate {
            enable: "scgc5",
            reset: None,
            config: None,
            bit: "lpuart2",
        }),
    },
    Peripheral {
        name: "QUADSPI0",
        address: 0x4005A000,
        driver_name: "",
        signals: &[
            Signal {
                name: "A_DATA0",
                pins: &[SignalPin {
                    pin: "PTE2",
                    alt: 5u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "A_DATA1",
                pins: &[SignalPin {
                    pin: "PTE4",
                    alt: 5u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "A_DATA2",
                pins: &[SignalPin {
                    pin: "PTE3",
                    alt: 5u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "A_DATA3",
                pins: &[SignalPin {
                    pin: "PTE0",
                    alt: 5u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "A_DQS",
                pins: &[SignalPin {
                    pin: "PTE11",
                    alt: 7u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "A_SCLK",
                pins: &[SignalPin {
                    pin: "PTE1",
                    alt: 5u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "A_SS0_B",
                pins: &[SignalPin {
                    pin: "PTE5",
                    alt: 5u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "A_SS1_B",
                pins: &[SignalPin {
                    pin: "PTE7",
                    alt: 7u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "B_DATA0",
                pins: &[SignalPin {
                    pin: "PTE8",
                    alt: 5u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "B_DATA1",
                pins: &[SignalPin {
                    pin: "PTE10",
                    alt: 5u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "B_DATA2",
                pins: &[SignalPin {
                    pin: "PTE9",
                    alt: 5u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "B_DATA3",
                pins: &[SignalPin {
                    pin: "PTE6",
                    alt: 5u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "B_SCLK",
                pins: &[SignalPin {
                    pin: "PTE7",
                    alt: 5u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "B_SS0_B",
                pins: &[SignalPin {
                    pin: "PTE11",
                    alt: 5u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
        ],
        flexcomm: None,
        dma_muxing: &[
            DmaMux {
                signal: "QSPI0Rx",
                mux: "DMAMUX",
                request: 25,
            },
            DmaMux {
                signal: "QSPI0Tx",
                mux: "DMAMUX",
                request: 26,
            },
        ],
        gate: Some(Gate {
            enable: "scgc5",
            reset: None,
            config: None,
            bit: "qspi0",
        }),
    },
    Peripheral {
        name: "FLEXIO0",
        address: 0x4005F000,
        driver_name: "",
        signals: &[
            Signal {
                name: "D0",
                pins: &[SignalPin {
                    pin: "PTB0",
                    alt: 7u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "D1",
                pins: &[SignalPin {
                    pin: "PTB1",
                    alt: 7u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "D2",
                pins: &[SignalPin {
                    pin: "PTB2",
                    alt: 7u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "D3",
                pins: &[SignalPin {
                    pin: "PTB3",
                    alt: 7u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "D4",
                pins: &[SignalPin {
                    pin: "PTB10",
                    alt: 7u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "D5",
                pins: &[SignalPin {
                    pin: "PTB11",
                    alt: 7u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "D6",
                pins: &[SignalPin {
                    pin: "PTB18",
                    alt: 7u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "D7",
                pins: &[SignalPin {
                    pin: "PTB19",
                    alt: 7u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "D8",
                pins: &[SignalPin {
                    pin: "PTB20",
                    alt: 7u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "D9",
                pins: &[SignalPin {
                    pin: "PTB21",
                    alt: 7u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "D10",
                pins: &[
                    SignalPin {
                        pin: "PTA0",
                        alt: 5u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTB22",
                        alt: 7u8,
                        iomuxc_daisy: None,
                    },
                ],
                iomuxc_daisy: None,
            },
            Signal {
                name: "D11",
                pins: &[
                    SignalPin {
                        pin: "PTA1",
                        alt: 5u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTB23",
                        alt: 7u8,
                        iomuxc_daisy: None,
                    },
                ],
                iomuxc_daisy: None,
            },
            Signal {
                name: "D12",
                pins: &[
                    SignalPin {
                        pin: "PTA2",
                        alt: 5u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTC0",
                        alt: 7u8,
                        iomuxc_daisy: None,
                    },
                ],
                iomuxc_daisy: None,
            },
            Signal {
                name: "D13",
                pins: &[
                    SignalPin {
                        pin: "PTA3",
                        alt: 5u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTC1",
                        alt: 7u8,
                        iomuxc_daisy: None,
                    },
                ],
                iomuxc_daisy: None,
            },
            Signal {
                name: "D14",
                pins: &[
                    SignalPin {
                        pin: "PTA4",
                        alt: 5u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTC6",
                        alt: 7u8,
                        iomuxc_daisy: None,
                    },
                ],
                iomuxc_daisy: None,
            },
            Signal {
                name: "D15",
                pins: &[
                    SignalPin {
                        pin: "PTA5",
                        alt: 5u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTC7",
                        alt: 7u8,
                        iomuxc_daisy: None,
                    },
                ],
                iomuxc_daisy: None,
            },
            Signal {
                name: "D16",
                pins: &[
                    SignalPin {
                        pin: "PTA10",
                        alt: 5u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTC8",
                        alt: 7u8,
                        iomuxc_daisy: None,
                    },
                ],
                iomuxc_daisy: None,
            },
            Signal {
                name: "D17",
                pins: &[
                    SignalPin {
                        pin: "PTA11",
                        alt: 5u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTC9",
                        alt: 7u8,
                        iomuxc_daisy: None,
                    },
                ],
                iomuxc_daisy: None,
            },
            Signal {
                name: "D18",
                pins: &[
                    SignalPin {
                        pin: "PTA12",
                        alt: 5u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTC10",
                        alt: 7u8,
                        iomuxc_daisy: None,
                    },
                ],
                iomuxc_daisy: None,
            },
            Signal {
                name: "D19",
                pins: &[
                    SignalPin {
                        pin: "PTA13",
                        alt: 5u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTC11",
                        alt: 7u8,
                        iomuxc_daisy: None,
                    },
                ],
                iomuxc_daisy: None,
            },
            Signal {
                name: "D20",
                pins: &[
                    SignalPin {
                        pin: "PTA14",
                        alt: 5u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTC14",
                        alt: 7u8,
                        iomuxc_daisy: None,
                    },
                ],
                iomuxc_daisy: None,
            },
            Signal {
                name: "D21",
                pins: &[
                    SignalPin {
                        pin: "PTA15",
                        alt: 5u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTC15",
                        alt: 7u8,
                        iomuxc_daisy: None,
                    },
                ],
                iomuxc_daisy: None,
            },
            Signal {
                name: "D22",
                pins: &[
                    SignalPin {
                        pin: "PTA16",
                        alt: 5u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTD0",
                        alt: 7u8,
                        iomuxc_daisy: None,
                    },
                ],
                iomuxc_daisy: None,
            },
            Signal {
                name: "D23",
                pins: &[
                    SignalPin {
                        pin: "PTA17",
                        alt: 5u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTD1",
                        alt: 7u8,
                        iomuxc_daisy: None,
                    },
                ],
                iomuxc_daisy: None,
            },
            Signal {
                name: "D24",
                pins: &[SignalPin {
                    pin: "PTD8",
                    alt: 7u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "D25",
                pins: &[SignalPin {
                    pin: "PTD9",
                    alt: 7u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "D26",
                pins: &[SignalPin {
                    pin: "PTD10",
                    alt: 7u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "D27",
                pins: &[SignalPin {
                    pin: "PTD11",
                    alt: 7u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "D28",
                pins: &[SignalPin {
                    pin: "PTD12",
                    alt: 7u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "D29",
                pins: &[SignalPin {
                    pin: "PTD13",
                    alt: 7u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "D30",
                pins: &[SignalPin {
                    pin: "PTD14",
                    alt: 7u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "D31",
                pins: &[SignalPin {
                    pin: "PTD15",
                    alt: 7u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
        ],
        flexcomm: None,
        dma_muxing: &[
            DmaMux {
                signal: "FlexIO0Channel0",
                mux: "DMAMUX",
                request: 1,
            },
            DmaMux {
                signal: "FlexIO0Channel1",
                mux: "DMAMUX",
                request: 2,
            },
            DmaMux {
                signal: "FlexIO0Channel2",
                mux: "DMAMUX",
                request: 3,
            },
            DmaMux {
                signal: "FlexIO0Channel3",
                mux: "DMAMUX",
                request: 4,
            },
            DmaMux {
                signal: "FlexIO0Channel4",
                mux: "DMAMUX",
                request: 5,
            },
            DmaMux {
                signal: "FlexIO0Channel5",
                mux: "DMAMUX",
                request: 6,
            },
            DmaMux {
                signal: "FlexIO0Channel6",
                mux: "DMAMUX",
                request: 7,
            },
            DmaMux {
                signal: "FlexIO0Channel7",
                mux: "DMAMUX",
                request: 8,
            },
        ],
        gate: Some(Gate {
            enable: "scgc5",
            reset: None,
            config: None,
            bit: "flexio0",
        }),
    },
    Peripheral {
        name: "EMVSIM0",
        address: 0x4004E000,
        driver_name: "",
        signals: &[
            Signal {
                name: "CLK",
                pins: &[SignalPin {
                    pin: "PTA0",
                    alt: 6u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "IO",
                pins: &[SignalPin {
                    pin: "PTA1",
                    alt: 6u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "PD",
                pins: &[SignalPin {
                    pin: "PTA2",
                    alt: 6u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "RST",
                pins: &[SignalPin {
                    pin: "PTA3",
                    alt: 6u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "VCCEN",
                pins: &[SignalPin {
                    pin: "PTA4",
                    alt: 6u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
        ],
        flexcomm: None,
        dma_muxing: &[
            DmaMux {
                signal: "EMVSIM0Rx",
                mux: "DMAMUX",
                request: 43,
            },
            DmaMux {
                signal: "EMVSIM0Tx",
                mux: "DMAMUX",
                request: 44,
            },
        ],
        gate: Some(Gate {
            enable: "scgc5",
            reset: None,
            config: None,
            bit: "emvsim0",
        }),
    },
    Peripheral {
        name: "EMVSIM1",
        address: 0x4004F000,
        driver_name: "",
        signals: &[
            Signal {
                name: "CLK",
                pins: &[SignalPin {
                    pin: "PTB5",
                    alt: 2u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "IO",
                pins: &[SignalPin {
                    pin: "PTB4",
                    alt: 2u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "PD",
                pins: &[SignalPin {
                    pin: "PTB7",
                    alt: 2u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "RST",
                pins: &[SignalPin {
                    pin: "PTB8",
                    alt: 2u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "VCCEN",
                pins: &[
                    SignalPin {
                        pin: "PTA10",
                        alt: 4u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTB6",
                        alt: 2u8,
                        iomuxc_daisy: None,
                    },
                ],
                iomuxc_daisy: None,
            },
        ],
        flexcomm: None,
        dma_muxing: &[
            DmaMux {
                signal: "EMVSIM1Rx",
                mux: "DMAMUX",
                request: 45,
            },
            DmaMux {
                signal: "EMVSIM1Tx",
                mux: "DMAMUX",
                request: 46,
            },
        ],
        gate: Some(Gate {
            enable: "scgc5",
            reset: None,
            config: None,
            bit: "emvsim1",
        }),
    },
    Peripheral {
        name: "USB0",
        address: 0x40072000,
        driver_name: "",
        signals: &[
            Signal {
                name: "CLKIN",
                pins: &[SignalPin {
                    pin: "PTA5",
                    alt: 2u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "SOF_OUT",
                pins: &[
                    SignalPin {
                        pin: "PTE5",
                        alt: 7u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTC0",
                        alt: 4u8,
                        iomuxc_daisy: None,
                    },
                    SignalPin {
                        pin: "PTC7",
                        alt: 3u8,
                        iomuxc_daisy: None,
                    },
                ],
                iomuxc_daisy: None,
            },
        ],
        flexcomm: None,
        dma_muxing: &[],
        gate: Some(Gate {
            enable: "scgc4",
            reset: None,
            config: None,
            bit: "usbotg",
        }),
    },
    Peripheral {
        name: "SIM",
        address: 0x40047000,
        driver_name: "",
        signals: &[Signal {
            name: "CLKOUT",
            pins: &[SignalPin {
                pin: "PTC3",
                alt: 5u8,
                iomuxc_daisy: None,
            }],
            iomuxc_daisy: None,
        }],
        flexcomm: None,
        dma_muxing: &[],
        gate: None,
    },
    Peripheral {
        name: "MCG",
        address: 0x40064000,
        driver_name: "",
        signals: &[],
        flexcomm: None,
        dma_muxing: &[],
        gate: None,
    },
    Peripheral {
        name: "OSC",
        address: 0x40065000,
        driver_name: "",
        signals: &[
            Signal {
                name: "EXTAL0",
                pins: &[SignalPin {
                    pin: "PTA18",
                    alt: 0u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "XTAL0",
                pins: &[SignalPin {
                    pin: "PTA19",
                    alt: 0u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
        ],
        flexcomm: None,
        dma_muxing: &[],
        gate: None,
    },
    Peripheral {
        name: "PMC",
        address: 0x4007D000,
        driver_name: "",
        signals: &[],
        flexcomm: None,
        dma_muxing: &[],
        gate: None,
    },
    Peripheral {
        name: "SMC",
        address: 0x4007E000,
        driver_name: "",
        signals: &[],
        flexcomm: None,
        dma_muxing: &[],
        gate: None,
    },
    Peripheral {
        name: "RCM",
        address: 0x4007F000,
        driver_name: "",
        signals: &[],
        flexcomm: None,
        dma_muxing: &[],
        gate: None,
    },
    Peripheral {
        name: "LLWU",
        address: 0x4007C000,
        driver_name: "",
        signals: &[
            Signal {
                name: "P0",
                pins: &[SignalPin {
                    pin: "PTE1",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "P1",
                pins: &[SignalPin {
                    pin: "PTE2",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "P2",
                pins: &[SignalPin {
                    pin: "PTE4",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "P3",
                pins: &[SignalPin {
                    pin: "PTA4",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "P4",
                pins: &[SignalPin {
                    pin: "PTA13",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "P5",
                pins: &[SignalPin {
                    pin: "PTB0",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "P6",
                pins: &[SignalPin {
                    pin: "PTC1",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "P7",
                pins: &[SignalPin {
                    pin: "PTC3",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "P8",
                pins: &[SignalPin {
                    pin: "PTC4",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "P9",
                pins: &[SignalPin {
                    pin: "PTC5",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "P10",
                pins: &[SignalPin {
                    pin: "PTC6",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "P11",
                pins: &[SignalPin {
                    pin: "PTC11",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "P12",
                pins: &[SignalPin {
                    pin: "PTD0",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "P13",
                pins: &[SignalPin {
                    pin: "PTD2",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "P14",
                pins: &[SignalPin {
                    pin: "PTD4",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "P15",
                pins: &[SignalPin {
                    pin: "PTD6",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "P16",
                pins: &[SignalPin {
                    pin: "PTE6",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "P17",
                pins: &[SignalPin {
                    pin: "PTE9",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "P18",
                pins: &[SignalPin {
                    pin: "PTE10",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "P22",
                pins: &[SignalPin {
                    pin: "PTA10",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "P23",
                pins: &[SignalPin {
                    pin: "PTA11",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "P24",
                pins: &[SignalPin {
                    pin: "PTD8",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "P25",
                pins: &[SignalPin {
                    pin: "PTD11",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
        ],
        flexcomm: None,
        dma_muxing: &[],
        gate: None,
    },
    Peripheral {
        name: "PORTA",
        address: 0x40049000,
        driver_name: "",
        signals: &[],
        flexcomm: None,
        dma_muxing: &[DmaMux {
            signal: "PortA",
            mux: "DMAMUX",
            request: 47,
        }],
        gate: Some(Gate {
            enable: "scgc5",
            reset: None,
            config: None,
            bit: "pta",
        }),
    },
    Peripheral {
        name: "PORTB",
        address: 0x4004A000,
        driver_name: "",
        signals: &[],
        flexcomm: None,
        dma_muxing: &[DmaMux {
            signal: "PortB",
            mux: "DMAMUX",
            request: 48,
        }],
        gate: Some(Gate {
            enable: "scgc5",
            reset: None,
            config: None,
            bit: "ptb",
        }),
    },
    Peripheral {
        name: "PORTC",
        address: 0x4004B000,
        driver_name: "",
        signals: &[],
        flexcomm: None,
        dma_muxing: &[DmaMux {
            signal: "PortC",
            mux: "DMAMUX",
            request: 49,
        }],
        gate: Some(Gate {
            enable: "scgc5",
            reset: None,
            config: None,
            bit: "ptc",
        }),
    },
    Peripheral {
        name: "PORTD",
        address: 0x4004C000,
        driver_name: "",
        signals: &[],
        flexcomm: None,
        dma_muxing: &[DmaMux {
            signal: "PortD",
            mux: "DMAMUX",
            request: 50,
        }],
        gate: Some(Gate {
            enable: "scgc5",
            reset: None,
            config: None,
            bit: "ptd",
        }),
    },
    Peripheral {
        name: "PORTE",
        address: 0x4004D000,
        driver_name: "",
        signals: &[],
        flexcomm: None,
        dma_muxing: &[DmaMux {
            signal: "PortE",
            mux: "DMAMUX",
            request: 51,
        }],
        gate: Some(Gate {
            enable: "scgc5",
            reset: None,
            config: None,
            bit: "pte",
        }),
    },
    Peripheral {
        name: "GPIOA",
        address: 0x400FF000,
        driver_name: "",
        signals: &[
            Signal {
                name: "0",
                pins: &[SignalPin {
                    pin: "PTA0",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "1",
                pins: &[SignalPin {
                    pin: "PTA1",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "2",
                pins: &[SignalPin {
                    pin: "PTA2",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "3",
                pins: &[SignalPin {
                    pin: "PTA3",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "4",
                pins: &[SignalPin {
                    pin: "PTA4",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "5",
                pins: &[SignalPin {
                    pin: "PTA5",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "10",
                pins: &[SignalPin {
                    pin: "PTA10",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "11",
                pins: &[SignalPin {
                    pin: "PTA11",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "12",
                pins: &[SignalPin {
                    pin: "PTA12",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "13",
                pins: &[SignalPin {
                    pin: "PTA13",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "14",
                pins: &[SignalPin {
                    pin: "PTA14",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "15",
                pins: &[SignalPin {
                    pin: "PTA15",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "16",
                pins: &[SignalPin {
                    pin: "PTA16",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "17",
                pins: &[SignalPin {
                    pin: "PTA17",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "18",
                pins: &[SignalPin {
                    pin: "PTA18",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "19",
                pins: &[SignalPin {
                    pin: "PTA19",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "29",
                pins: &[SignalPin {
                    pin: "PTA29",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
        ],
        flexcomm: None,
        dma_muxing: &[],
        gate: None,
    },
    Peripheral {
        name: "GPIOB",
        address: 0x400FF040,
        driver_name: "",
        signals: &[
            Signal {
                name: "0",
                pins: &[SignalPin {
                    pin: "PTB0",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "1",
                pins: &[SignalPin {
                    pin: "PTB1",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "2",
                pins: &[SignalPin {
                    pin: "PTB2",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "3",
                pins: &[SignalPin {
                    pin: "PTB3",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "4",
                pins: &[SignalPin {
                    pin: "PTB4",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "5",
                pins: &[SignalPin {
                    pin: "PTB5",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "6",
                pins: &[SignalPin {
                    pin: "PTB6",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "7",
                pins: &[SignalPin {
                    pin: "PTB7",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "8",
                pins: &[SignalPin {
                    pin: "PTB8",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "9",
                pins: &[SignalPin {
                    pin: "PTB9",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "10",
                pins: &[SignalPin {
                    pin: "PTB10",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "11",
                pins: &[SignalPin {
                    pin: "PTB11",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "16",
                pins: &[SignalPin {
                    pin: "PTB16",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "17",
                pins: &[SignalPin {
                    pin: "PTB17",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "18",
                pins: &[SignalPin {
                    pin: "PTB18",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "19",
                pins: &[SignalPin {
                    pin: "PTB19",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "20",
                pins: &[SignalPin {
                    pin: "PTB20",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "21",
                pins: &[SignalPin {
                    pin: "PTB21",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "22",
                pins: &[SignalPin {
                    pin: "PTB22",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "23",
                pins: &[SignalPin {
                    pin: "PTB23",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
        ],
        flexcomm: None,
        dma_muxing: &[],
        gate: None,
    },
    Peripheral {
        name: "GPIOC",
        address: 0x400FF080,
        driver_name: "",
        signals: &[
            Signal {
                name: "0",
                pins: &[SignalPin {
                    pin: "PTC0",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "1",
                pins: &[SignalPin {
                    pin: "PTC1",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "2",
                pins: &[SignalPin {
                    pin: "PTC2",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "3",
                pins: &[SignalPin {
                    pin: "PTC3",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "4",
                pins: &[SignalPin {
                    pin: "PTC4",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "5",
                pins: &[SignalPin {
                    pin: "PTC5",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "6",
                pins: &[SignalPin {
                    pin: "PTC6",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "7",
                pins: &[SignalPin {
                    pin: "PTC7",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "8",
                pins: &[SignalPin {
                    pin: "PTC8",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "9",
                pins: &[SignalPin {
                    pin: "PTC9",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "10",
                pins: &[SignalPin {
                    pin: "PTC10",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "11",
                pins: &[SignalPin {
                    pin: "PTC11",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "12",
                pins: &[SignalPin {
                    pin: "PTC12",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "13",
                pins: &[SignalPin {
                    pin: "PTC13",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "14",
                pins: &[SignalPin {
                    pin: "PTC14",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "15",
                pins: &[SignalPin {
                    pin: "PTC15",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "16",
                pins: &[SignalPin {
                    pin: "PTC16",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "17",
                pins: &[SignalPin {
                    pin: "PTC17",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "18",
                pins: &[SignalPin {
                    pin: "PTC18",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "19",
                pins: &[SignalPin {
                    pin: "PTC19",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
        ],
        flexcomm: None,
        dma_muxing: &[],
        gate: None,
    },
    Peripheral {
        name: "GPIOD",
        address: 0x400FF0C0,
        driver_name: "",
        signals: &[
            Signal {
                name: "0",
                pins: &[SignalPin {
                    pin: "PTD0",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "1",
                pins: &[SignalPin {
                    pin: "PTD1",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "2",
                pins: &[SignalPin {
                    pin: "PTD2",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "3",
                pins: &[SignalPin {
                    pin: "PTD3",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "4",
                pins: &[SignalPin {
                    pin: "PTD4",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "5",
                pins: &[SignalPin {
                    pin: "PTD5",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "6",
                pins: &[SignalPin {
                    pin: "PTD6",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "7",
                pins: &[SignalPin {
                    pin: "PTD7",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "8",
                pins: &[SignalPin {
                    pin: "PTD8",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "9",
                pins: &[SignalPin {
                    pin: "PTD9",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "10",
                pins: &[SignalPin {
                    pin: "PTD10",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "11",
                pins: &[SignalPin {
                    pin: "PTD11",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "12",
                pins: &[SignalPin {
                    pin: "PTD12",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "13",
                pins: &[SignalPin {
                    pin: "PTD13",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "14",
                pins: &[SignalPin {
                    pin: "PTD14",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "15",
                pins: &[SignalPin {
                    pin: "PTD15",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
        ],
        flexcomm: None,
        dma_muxing: &[],
        gate: None,
    },
    Peripheral {
        name: "GPIOE",
        address: 0x400FF100,
        driver_name: "",
        signals: &[
            Signal {
                name: "0",
                pins: &[SignalPin {
                    pin: "PTE0",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "1",
                pins: &[SignalPin {
                    pin: "PTE1",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "2",
                pins: &[SignalPin {
                    pin: "PTE2",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "3",
                pins: &[SignalPin {
                    pin: "PTE3",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "4",
                pins: &[SignalPin {
                    pin: "PTE4",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "5",
                pins: &[SignalPin {
                    pin: "PTE5",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "6",
                pins: &[SignalPin {
                    pin: "PTE6",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "7",
                pins: &[SignalPin {
                    pin: "PTE7",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "8",
                pins: &[SignalPin {
                    pin: "PTE8",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "9",
                pins: &[SignalPin {
                    pin: "PTE9",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "10",
                pins: &[SignalPin {
                    pin: "PTE10",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
            Signal {
                name: "11",
                pins: &[SignalPin {
                    pin: "PTE11",
                    alt: 1u8,
                    iomuxc_daisy: None,
                }],
                iomuxc_daisy: None,
            },
        ],
        flexcomm: None,
        dma_muxing: &[],
        gate: None,
    },
];
pub const INTERRUPTS: &[(&str, u32)] = &[
    ("DMA0_DMA4", 0u32),
    ("DMA1_DMA5", 1u32),
    ("DMA2_DMA6", 2u32),
    ("DMA3_DMA7", 3u32),
    ("DMA_Error", 4u32),
    ("FLEXIO0", 5u32),
    ("TPM0", 6u32),
    ("TPM1", 7u32),
    ("TPM2", 8u32),
    ("PIT0", 9u32),
    ("SPI0", 10u32),
    ("EMVSIM0", 11u32),
    ("LPUART0", 12u32),
    ("LPUART1", 13u32),
    ("I2C0", 14u32),
    ("QSPI0", 15u32),
    ("PORTA", 17u32),
    ("PORTB", 18u32),
    ("PORTC", 19u32),
    ("PORTD", 20u32),
    ("PORTE", 21u32),
    ("LLWU", 22u32),
    ("LTC0", 23u32),
    ("USB0", 24u32),
    ("ADC0", 25u32),
    ("LPTMR0", 26u32),
    ("RTC_Seconds", 27u32),
    ("INTMUX0_0", 28u32),
    ("INTMUX0_1", 29u32),
    ("INTMUX0_2", 30u32),
    ("INTMUX0_3", 31u32),
];
