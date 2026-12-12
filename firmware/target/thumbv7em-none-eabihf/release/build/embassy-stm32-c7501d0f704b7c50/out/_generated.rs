embassy_hal_internal::peripherals_definition!(
    PA0,
    PA1,
    PA2,
    PA3,
    PA4,
    PA5,
    PA6,
    PA7,
    PA8,
    PA9,
    PA10,
    PA11,
    PA12,
    PA13,
    PA14,
    PA15,
    PB0,
    PB1,
    PB2,
    PB3,
    PB4,
    PB5,
    PB6,
    PB7,
    PB8,
    PB9,
    PB10,
    PB12,
    PB13,
    PB14,
    PB15,
    PC0,
    PC1,
    PC2,
    PC3,
    PC4,
    PC5,
    PC6,
    PC7,
    PC8,
    PC9,
    PC10,
    PC11,
    PC12,
    PC13,
    PC14,
    PC15,
    PD2,
    PH0,
    PH1,
    ADC1,
    ADC1_COMMON,
    CRC,
    DBGMCU,
    DMA1,
    DMA2,
    FLASH,
    I2C1,
    I2C2,
    I2C3,
    IWDG,
    PWR,
    MCO1,
    MCO2,
    RCC,
    RTC,
    SDIO,
    SPI1,
    SPI2,
    SPI3,
    SYSCFG,
    TIM1,
    TIM10,
    TIM11,
    TIM2,
    TIM3,
    TIM4,
    TIM5,
    TIM9,
    TS_CAL1,
    TS_CAL2,
    UID,
    USART1,
    USART2,
    USART6,
    USB_OTG_FS,
    WWDG,
    EXTI0,
    EXTI1,
    EXTI2,
    EXTI3,
    EXTI4,
    EXTI5,
    EXTI6,
    EXTI7,
    EXTI8,
    EXTI9,
    EXTI10,
    EXTI11,
    EXTI12,
    EXTI13,
    EXTI14,
    EXTI15,
    DMA1_CH0,
    DMA1_CH1,
    DMA1_CH2,
    DMA1_CH3,
    DMA1_CH4,
    DMA1_CH5,
    DMA1_CH6,
    DMA1_CH7,
    DMA2_CH0,
    DMA2_CH1,
    DMA2_CH2,
    DMA2_CH3,
    DMA2_CH4,
    DMA2_CH5,
    DMA2_CH6,
    DMA2_CH7
);
embassy_hal_internal::peripherals_struct!(
    PA0,
    PA1,
    PA2,
    PA3,
    PA4,
    PA5,
    PA6,
    PA7,
    PA8,
    PA9,
    PA10,
    PA11,
    PA12,
    PA13,
    PA14,
    PA15,
    PB0,
    PB1,
    PB2,
    PB3,
    PB4,
    PB5,
    PB6,
    PB7,
    PB8,
    PB9,
    PB10,
    PB12,
    PB13,
    PB14,
    PB15,
    PC0,
    PC1,
    PC2,
    PC3,
    PC4,
    PC5,
    PC6,
    PC7,
    PC8,
    PC9,
    PC10,
    PC11,
    PC12,
    PC13,
    PC14,
    PC15,
    PD2,
    PH0,
    PH1,
    ADC1,
    ADC1_COMMON,
    CRC,
    DBGMCU,
    DMA1,
    DMA2,
    FLASH,
    I2C1,
    I2C2,
    I2C3,
    IWDG,
    PWR,
    MCO1,
    MCO2,
    RCC,
    RTC,
    SDIO,
    SPI1,
    SPI2,
    SPI3,
    SYSCFG,
    TIM1,
    TIM10,
    TIM11,
    TIM3,
    TIM4,
    TIM5,
    TIM9,
    TS_CAL1,
    TS_CAL2,
    UID,
    USART1,
    USART2,
    USART6,
    USB_OTG_FS,
    WWDG,
    EXTI0,
    EXTI1,
    EXTI2,
    EXTI3,
    EXTI4,
    EXTI5,
    EXTI6,
    EXTI7,
    EXTI8,
    EXTI9,
    EXTI10,
    EXTI11,
    EXTI12,
    EXTI13,
    EXTI14,
    EXTI15,
    DMA1_CH0,
    DMA1_CH1,
    DMA1_CH2,
    DMA1_CH3,
    DMA1_CH4,
    DMA1_CH5,
    DMA1_CH6,
    DMA1_CH7,
    DMA2_CH0,
    DMA2_CH1,
    DMA2_CH2,
    DMA2_CH3,
    DMA2_CH4,
    DMA2_CH5,
    DMA2_CH6,
    DMA2_CH7
);
embassy_hal_internal::interrupt_mod!(
    WWDG,
    PVD,
    TAMP_STAMP,
    RTC_WKUP,
    FLASH,
    RCC,
    EXTI0,
    EXTI1,
    EXTI2,
    EXTI3,
    EXTI4,
    DMA1_STREAM0,
    DMA1_STREAM1,
    DMA1_STREAM2,
    DMA1_STREAM3,
    DMA1_STREAM4,
    DMA1_STREAM5,
    DMA1_STREAM6,
    ADC,
    EXTI9_5,
    TIM1_BRK_TIM9,
    TIM1_UP_TIM10,
    TIM1_TRG_COM_TIM11,
    TIM1_CC,
    TIM2,
    TIM3,
    TIM4,
    I2C1_EV,
    I2C1_ER,
    I2C2_EV,
    I2C2_ER,
    SPI1,
    SPI2,
    USART1,
    USART2,
    EXTI15_10,
    RTC_ALARM,
    OTG_FS_WKUP,
    DMA1_STREAM7,
    SDIO,
    TIM5,
    SPI3,
    DMA2_STREAM0,
    DMA2_STREAM1,
    DMA2_STREAM2,
    DMA2_STREAM3,
    DMA2_STREAM4,
    OTG_FS,
    DMA2_STREAM5,
    DMA2_STREAM6,
    DMA2_STREAM7,
    USART6,
    I2C3_EV,
    I2C3_ER,
    FPU,
    SPI4,
);
#[cfg(feature = "rt")]
#[interrupt]
fn TIM2() {
    crate::time_driver::get_driver().on_interrupt();
}
#[doc = r" The peripheral used by the time driver."]
pub(crate) type TimeDriverPeripheral = crate::peripherals::TIM2;
pub const MAX_ERASE_SIZE: usize = 131072u32 as usize;
pub mod flash_regions {
    impl crate::flash::FlashBank {
        #[doc = r" Absolute base address."]
        pub fn base(&self) -> u32 {
            match self {
                crate::flash::FlashBank::Bank1 => 134217728u32,
                crate::flash::FlashBank::Bank2 => panic!("Bank 2 not present"),
                crate::flash::FlashBank::Otp => 536836096u32,
            }
        }
    }
    pub const BANK1_REGION1: crate::flash::FlashRegion = crate::flash::FlashRegion {
        bank: crate::flash::FlashBank::Bank1,
        offset: 0u32,
        size: 65536u32,
        erase_size: 16384u32,
        write_size: 4u32,
        erase_value: 255u8,
        _ensure_internal: (),
    };
    #[cfg(flash)]
    pub struct Bank1Region1<'d, MODE = crate::flash::Async>(
        pub &'static crate::flash::FlashRegion,
        pub(crate) embassy_hal_internal::Peri<'d, crate::peripherals::FLASH>,
        pub(crate) core::marker::PhantomData<MODE>,
    );
    pub const BANK1_REGION2: crate::flash::FlashRegion = crate::flash::FlashRegion {
        bank: crate::flash::FlashBank::Bank1,
        offset: 65536u32,
        size: 65536u32,
        erase_size: 65536u32,
        write_size: 4u32,
        erase_value: 255u8,
        _ensure_internal: (),
    };
    #[cfg(flash)]
    pub struct Bank1Region2<'d, MODE = crate::flash::Async>(
        pub &'static crate::flash::FlashRegion,
        pub(crate) embassy_hal_internal::Peri<'d, crate::peripherals::FLASH>,
        pub(crate) core::marker::PhantomData<MODE>,
    );
    pub const BANK1_REGION3: crate::flash::FlashRegion = crate::flash::FlashRegion {
        bank: crate::flash::FlashBank::Bank1,
        offset: 131072u32,
        size: 393216u32,
        erase_size: 131072u32,
        write_size: 4u32,
        erase_value: 255u8,
        _ensure_internal: (),
    };
    #[cfg(flash)]
    pub struct Bank1Region3<'d, MODE = crate::flash::Async>(
        pub &'static crate::flash::FlashRegion,
        pub(crate) embassy_hal_internal::Peri<'d, crate::peripherals::FLASH>,
        pub(crate) core::marker::PhantomData<MODE>,
    );
    pub const OTP_REGION: crate::flash::FlashRegion = crate::flash::FlashRegion {
        bank: crate::flash::FlashBank::Otp,
        offset: 0u32,
        size: 528u32,
        erase_size: 0u32,
        write_size: 4u32,
        erase_value: 255u8,
        _ensure_internal: (),
    };
    #[cfg(flash)]
    pub struct OTPRegion<'d, MODE = crate::flash::Async>(
        pub &'static crate::flash::FlashRegion,
        pub(crate) embassy_hal_internal::Peri<'d, crate::peripherals::FLASH>,
        pub(crate) core::marker::PhantomData<MODE>,
    );
    #[cfg(flash)]
    pub struct FlashLayout<'d, MODE = crate::flash::Async> {
        pub bank1_region1: Bank1Region1<'d, MODE>,
        pub bank1_region2: Bank1Region2<'d, MODE>,
        pub bank1_region3: Bank1Region3<'d, MODE>,
        pub otp_region: OTPRegion<'d, MODE>,
        _mode: core::marker::PhantomData<MODE>,
    }
    #[cfg(flash)]
    impl<'d, MODE> FlashLayout<'d, MODE> {
        pub(crate) fn new(p: embassy_hal_internal::Peri<'d, crate::peripherals::FLASH>) -> Self {
            Self {
                bank1_region1: Bank1Region1(
                    &BANK1_REGION1,
                    unsafe { p.clone_unchecked() },
                    core::marker::PhantomData,
                ),
                bank1_region2: Bank1Region2(
                    &BANK1_REGION2,
                    unsafe { p.clone_unchecked() },
                    core::marker::PhantomData,
                ),
                bank1_region3: Bank1Region3(
                    &BANK1_REGION3,
                    unsafe { p.clone_unchecked() },
                    core::marker::PhantomData,
                ),
                otp_region: OTPRegion(
                    &OTP_REGION,
                    unsafe { p.clone_unchecked() },
                    core::marker::PhantomData,
                ),
                _mode: core::marker::PhantomData,
            }
        }
    }
    pub const FLASH_REGIONS: [&crate::flash::FlashRegion; 4usize] =
        [&BANK1_REGION1, &BANK1_REGION2, &BANK1_REGION3, &OTP_REGION];
}
impl crate::rcc::SealedRccPeripheral for peripherals::ADC1 {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "ADC1" , "pclk2")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "ADC1" , "pclk2")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            None,
            (17u8, 8u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::ADC1 {}
impl crate::rcc::SealedRccPeripheral for peripherals::CRC {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . hclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "CRC" , "hclk1")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . hclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "CRC" , "hclk1")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((4u8, 12u8)),
            (12u8, 12u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::CRC {}
impl crate::rcc::SealedRccPeripheral for peripherals::DMA1 {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . hclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "DMA1" , "hclk1")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . hclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "DMA1" , "hclk1")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((4u8, 21u8)),
            (12u8, 21u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::DMA1 {}
impl crate::rcc::SealedRccPeripheral for peripherals::DMA2 {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . hclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "DMA2" , "hclk1")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . hclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "DMA2" , "hclk1")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((4u8, 22u8)),
            (12u8, 22u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::DMA2 {}
impl crate::rcc::SealedRccPeripheral for peripherals::I2C1 {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "I2C1" , "pclk1")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "I2C1" , "pclk1")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((8u8, 21u8)),
            (16u8, 21u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::I2C1 {}
impl crate::rcc::SealedRccPeripheral for peripherals::I2C2 {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "I2C2" , "pclk1")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "I2C2" , "pclk1")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((8u8, 22u8)),
            (16u8, 22u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::I2C2 {}
impl crate::rcc::SealedRccPeripheral for peripherals::I2C3 {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "I2C3" , "pclk1")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "I2C3" , "pclk1")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((8u8, 23u8)),
            (16u8, 23u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::I2C3 {}
impl crate::rcc::SealedRccPeripheral for peripherals::PWR {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "PWR" , "pclk1")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "PWR" , "pclk1")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((8u8, 28u8)),
            (16u8, 28u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::PWR {}
impl crate::rcc::SealedRccPeripheral for peripherals::RTC {
    fn frequency() -> crate::time::Hertz {
        match crate::pac::RCC.bdcr().read().rtcsel() {
            crate::pac::rcc::vals::Rtcsel::Hse => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . hse . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "RTC" , "hse")
            },
            crate::pac::rcc::vals::Rtcsel::Lse => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . lse . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "RTC" , "lse")
            },
            crate::pac::rcc::vals::Rtcsel::Lsi => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . lsi . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "RTC" , "lsi")
            },
            #[allow(unreachable_patterns)]
            _ => panic!(
                "attempted to use peripheral '{}' but its clock mux is not set to a valid \
                         clock. Change 'config.rcc.mux' to another clock.",
                "RTC"
            ),
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "RTC" , "pclk1")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            None,
            (16u8, 10u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Standby,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::RTC {}
impl crate::rcc::SealedRccPeripheral for peripherals::SDIO {
    fn frequency() -> crate::time::Hertz {
        match crate::pac::RCC.dckcfgr().read().sdiosel() {
            crate::pac::rcc::vals::Sdiosel::Clk48 => {
                match crate::pac::RCC.dckcfgr().read().clk48sel() {
                    crate::pac::rcc::vals::Clk48sel::Pll1Q => unsafe {
                        unwrap ! (crate :: rcc :: get_freqs () . pll1_q . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SDIO" , "pll1_q")
                    },
                    crate::pac::rcc::vals::Clk48sel::Pllsai1Q => unsafe {
                        unwrap ! (crate :: rcc :: get_freqs () . pllsai1_q . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SDIO" , "pllsai1_q")
                    },
                    #[allow(unreachable_patterns)]
                    _ => panic!(
                        "attempted to use peripheral '{}' but its clock mux is not set to a valid \
                         clock. Change 'config.rcc.mux' to another clock.",
                        "SDIO"
                    ),
                }
            }
            crate::pac::rcc::vals::Sdiosel::Sys => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . sys . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SDIO" , "sys")
            },
            #[allow(unreachable_patterns)]
            _ => panic!(
                "attempted to use peripheral '{}' but its clock mux is not set to a valid \
                         clock. Change 'config.rcc.mux' to another clock.",
                "SDIO"
            ),
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SDIO" , "pclk2")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((9u8, 11u8)),
            (17u8, 11u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::SDIO {}
impl crate::rcc::SealedRccPeripheral for peripherals::SPI1 {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SPI1" , "pclk2")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SPI1" , "pclk2")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((9u8, 12u8)),
            (17u8, 12u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::SPI1 {}
impl crate::rcc::SealedRccPeripheral for peripherals::SPI2 {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SPI2" , "pclk1")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SPI2" , "pclk1")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((8u8, 14u8)),
            (16u8, 14u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::SPI2 {}
impl crate::rcc::SealedRccPeripheral for peripherals::SPI3 {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SPI3" , "pclk1")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SPI3" , "pclk1")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((8u8, 15u8)),
            (16u8, 15u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::SPI3 {}
impl crate::rcc::SealedRccPeripheral for peripherals::SYSCFG {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SYSCFG" , "pclk2")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SYSCFG" , "pclk2")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((9u8, 14u8)),
            (17u8, 14u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::SYSCFG {}
impl crate::rcc::SealedRccPeripheral for peripherals::TIM1 {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk2_tim . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "TIM1" , "pclk2_tim")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "TIM1" , "pclk2")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((9u8, 0u8)),
            (17u8, 0u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::TIM1 {}
impl crate::rcc::SealedRccPeripheral for peripherals::TIM10 {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk2_tim . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "TIM10" , "pclk2_tim")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "TIM10" , "pclk2")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((9u8, 17u8)),
            (17u8, 17u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::TIM10 {}
impl crate::rcc::SealedRccPeripheral for peripherals::TIM11 {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk2_tim . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "TIM11" , "pclk2_tim")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "TIM11" , "pclk2")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((9u8, 18u8)),
            (17u8, 18u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::TIM11 {}
impl crate::rcc::SealedRccPeripheral for peripherals::TIM2 {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1_tim . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "TIM2" , "pclk1_tim")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "TIM2" , "pclk1")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((8u8, 0u8)),
            (16u8, 0u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::TIM2 {}
impl crate::rcc::SealedRccPeripheral for peripherals::TIM3 {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1_tim . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "TIM3" , "pclk1_tim")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "TIM3" , "pclk1")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((8u8, 1u8)),
            (16u8, 1u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::TIM3 {}
impl crate::rcc::SealedRccPeripheral for peripherals::TIM4 {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1_tim . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "TIM4" , "pclk1_tim")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "TIM4" , "pclk1")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((8u8, 2u8)),
            (16u8, 2u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::TIM4 {}
impl crate::rcc::SealedRccPeripheral for peripherals::TIM5 {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1_tim . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "TIM5" , "pclk1_tim")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "TIM5" , "pclk1")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((8u8, 3u8)),
            (16u8, 3u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::TIM5 {}
impl crate::rcc::SealedRccPeripheral for peripherals::TIM9 {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk2_tim . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "TIM9" , "pclk2_tim")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "TIM9" , "pclk2")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((9u8, 16u8)),
            (17u8, 16u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::TIM9 {}
impl crate::rcc::SealedRccPeripheral for peripherals::USART1 {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "USART1" , "pclk2")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "USART1" , "pclk2")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((9u8, 4u8)),
            (17u8, 4u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::USART1 {}
impl crate::rcc::SealedRccPeripheral for peripherals::USART2 {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "USART2" , "pclk1")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "USART2" , "pclk1")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((8u8, 17u8)),
            (16u8, 17u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::USART2 {}
impl crate::rcc::SealedRccPeripheral for peripherals::USART6 {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "USART6" , "pclk2")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "USART6" , "pclk2")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((9u8, 5u8)),
            (17u8, 5u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::USART6 {}
impl crate::rcc::SealedRccPeripheral for peripherals::USB_OTG_FS {
    fn frequency() -> crate::time::Hertz {
        match crate::pac::RCC.dckcfgr().read().clk48sel() {
            crate::pac::rcc::vals::Clk48sel::Pll1Q => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . pll1_q . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "USB_OTG_FS" , "pll1_q")
            },
            crate::pac::rcc::vals::Clk48sel::Pllsai1Q => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . pllsai1_q . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "USB_OTG_FS" , "pllsai1_q")
            },
            #[allow(unreachable_patterns)]
            _ => panic!(
                "attempted to use peripheral '{}' but its clock mux is not set to a valid \
                         clock. Change 'config.rcc.mux' to another clock.",
                "USB_OTG_FS"
            ),
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . hclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "USB_OTG_FS" , "hclk2")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((5u8, 7u8)),
            (13u8, 7u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::USB_OTG_FS {}
impl crate::rcc::SealedRccPeripheral for peripherals::WWDG {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "WWDG" , "pclk1")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "WWDG" , "pclk1")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((8u8, 11u8)),
            (16u8, 11u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::WWDG {}
pub(crate) static mut REFCOUNTS: [u8; 0usize] = [];
#[allow(non_camel_case_types)]
#[derive(Clone, Copy)]
pub(crate) enum RefcountIndex {}
pub mod mux {
    pub use crate::pac::rcc::vals::Clk48sel;
    pub use crate::pac::rcc::vals::Rtcsel;
    pub use crate::pac::rcc::vals::Sdiosel;
    #[derive(Clone, Copy)]
    #[non_exhaustive]
    pub struct ClockMux {
        pub rtcsel: Rtcsel,
        pub clk48sel: Clk48sel,
        pub sdiosel: Sdiosel,
    }
    impl ClockMux {
        pub(crate) const fn default() -> Self {
            unsafe { ::core::mem::zeroed() }
        }
    }
    impl Default for ClockMux {
        fn default() -> Self {
            Self::default()
        }
    }
    impl ClockMux {
        pub(crate) fn init(&self) {
            crate::pac::RCC.bdcr().modify(|w| {
                w.set_rtcsel(self.rtcsel);
            });
            crate::pac::RCC.dckcfgr().modify(|w| {
                w.set_clk48sel(self.clk48sel);
                w.set_sdiosel(self.sdiosel);
            });
        }
    }
}
#[derive(Clone, Copy, Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[repr(C)]
pub struct Clocks {
    pub hclk1: crate::time::MaybeHertz,
    pub hclk2: crate::time::MaybeHertz,
    pub hse: crate::time::MaybeHertz,
    pub lse: crate::time::MaybeHertz,
    pub lsi: crate::time::MaybeHertz,
    pub pclk1: crate::time::MaybeHertz,
    pub pclk1_tim: crate::time::MaybeHertz,
    pub pclk2: crate::time::MaybeHertz,
    pub pclk2_tim: crate::time::MaybeHertz,
    pub pll1_q: crate::time::MaybeHertz,
    pub plli2s1_p: crate::time::MaybeHertz,
    pub plli2s1_q: crate::time::MaybeHertz,
    pub plli2s1_r: crate::time::MaybeHertz,
    pub pllsai1_q: crate::time::MaybeHertz,
    pub rtc: crate::time::MaybeHertz,
    pub sys: crate::time::MaybeHertz,
}
pub unsafe fn init_mdma() {}
pub unsafe fn init_dma() {
    crate::pac::RCC.ahb1enr().modify(|w| w.set_dma1en(true));
    crate::pac::RCC.ahb1enr().modify(|w| w.set_dma2en(true));
}
pub unsafe fn init_bdma() {}
pub unsafe fn init_dmamux() {}
pub unsafe fn init_gpdma() {}
pub unsafe fn init_lpdma() {}
pub unsafe fn init_gpio() {
    crate::pac::RCC.ahb1enr().modify(|w| w.set_gpioaen(true));
    crate::pac::RCC.ahb1enr().modify(|w| w.set_gpioben(true));
    crate::pac::RCC.ahb1enr().modify(|w| w.set_gpiocen(true));
    crate::pac::RCC.ahb1enr().modify(|w| w.set_gpioden(true));
    crate::pac::RCC.ahb1enr().modify(|w| w.set_gpioeen(true));
    crate::pac::RCC.ahb1enr().modify(|w| w.set_gpiohen(true));
}
impl_adc_pin!(ADC1, PA0, 0u8);
impl_adc_pin!(ADC1, PA1, 1u8);
impl_adc_pin!(ADC1, PA2, 2u8);
impl_adc_pin!(ADC1, PA3, 3u8);
impl_adc_pin!(ADC1, PA4, 4u8);
impl_adc_pin!(ADC1, PA5, 5u8);
impl_adc_pin!(ADC1, PA6, 6u8);
impl_adc_pin!(ADC1, PA7, 7u8);
impl_adc_pin!(ADC1, PB0, 8u8);
impl_adc_pin!(ADC1, PB1, 9u8);
impl_adc_pin!(ADC1, PC0, 10u8);
impl_adc_pin!(ADC1, PC1, 11u8);
impl_adc_pin!(ADC1, PC2, 12u8);
impl_adc_pin!(ADC1, PC3, 13u8);
impl_adc_pin!(ADC1, PC4, 14u8);
impl_adc_pin!(ADC1, PC5, 15u8);
pin_trait_impl!(
    crate::i2c::SclPin,
    I2C1,
    PB6,
    4u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::i2c::SdaPin,
    I2C1,
    PB7,
    4u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::i2c::SclPin,
    I2C1,
    PB8,
    4u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::i2c::SdaPin,
    I2C1,
    PB9,
    4u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::i2c::SclPin,
    I2C2,
    PB10,
    4u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::i2c::SdaPin,
    I2C2,
    PB3,
    9u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::i2c::SclPin,
    I2C3,
    PA8,
    4u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::i2c::SdaPin,
    I2C3,
    PB4,
    9u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::i2c::SdaPin,
    I2C3,
    PC9,
    4u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(crate::rcc::McoPin, MCO1, PA8, 0u8);
pin_trait_impl!(crate::rcc::McoPin, MCO2, PC9, 0u8);
pin_trait_impl!(crate::sdmmc::D4Pin, SDIO, PB8, 12u8);
pin_trait_impl!(crate::sdmmc::D5Pin, SDIO, PB9, 12u8);
pin_trait_impl!(crate::sdmmc::D2Pin, SDIO, PC10, 12u8);
pin_trait_impl!(crate::sdmmc::D3Pin, SDIO, PC11, 12u8);
pin_trait_impl!(crate::sdmmc::CkPin, SDIO, PC12, 12u8);
pin_trait_impl!(crate::sdmmc::D6Pin, SDIO, PC6, 12u8);
pin_trait_impl!(crate::sdmmc::D7Pin, SDIO, PC7, 12u8);
pin_trait_impl!(crate::sdmmc::D0Pin, SDIO, PC8, 12u8);
pin_trait_impl!(crate::sdmmc::D1Pin, SDIO, PC9, 12u8);
pin_trait_impl!(crate::sdmmc::CmdPin, SDIO, PD2, 12u8);
pin_trait_impl!(
    crate::spi::CsPin,
    SPI1,
    PA15,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::CsPin,
    SPI1,
    PA4,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::SckPin,
    SPI1,
    PA5,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MisoPin,
    SPI1,
    PA6,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MosiPin,
    SPI1,
    PA7,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::SckPin,
    SPI1,
    PB3,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MisoPin,
    SPI1,
    PB4,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MosiPin,
    SPI1,
    PB5,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
impl_i2_ext_instance!(SPI2, I2S2);
pin_trait_impl!(
    crate::spi::CkPin,
    SPI2,
    PB10,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::SckPin,
    SPI2,
    PB10,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::WsPin,
    SPI2,
    PB12,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::CsPin,
    SPI2,
    PB12,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::CkPin,
    SPI2,
    PB13,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::SckPin,
    SPI2,
    PB13,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::SdExtPin,
    SPI2,
    PB14,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MisoPin,
    SPI2,
    PB14,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::I2sSdPin,
    SPI2,
    PB15,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MosiPin,
    SPI2,
    PB15,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::WsPin,
    SPI2,
    PB9,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::CsPin,
    SPI2,
    PB9,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::SdExtPin,
    SPI2,
    PC2,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MisoPin,
    SPI2,
    PC2,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::I2sSdPin,
    SPI2,
    PC3,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MosiPin,
    SPI2,
    PC3,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MckPin,
    SPI2,
    PC6,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
impl_i2_ext_instance!(SPI3, I2S3);
pin_trait_impl!(
    crate::spi::WsPin,
    SPI3,
    PA15,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::CsPin,
    SPI3,
    PA15,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::WsPin,
    SPI3,
    PA4,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::CsPin,
    SPI3,
    PA4,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::CkPin,
    SPI3,
    PB3,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::SckPin,
    SPI3,
    PB3,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::SdExtPin,
    SPI3,
    PB4,
    7u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MisoPin,
    SPI3,
    PB4,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::I2sSdPin,
    SPI3,
    PB5,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MosiPin,
    SPI3,
    PB5,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::CkPin,
    SPI3,
    PC10,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::SckPin,
    SPI3,
    PC10,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::SdExtPin,
    SPI3,
    PC11,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MisoPin,
    SPI3,
    PC11,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::I2sSdPin,
    SPI3,
    PC12,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MosiPin,
    SPI3,
    PC12,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MckPin,
    SPI3,
    PC7,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch3>,
    TIM1,
    PA10,
    1u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch4>,
    TIM1,
    PA11,
    1u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::ExternalTriggerPin,
    TIM1,
    PA12,
    1u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::BreakInputPin<BkIn1>,
    TIM1,
    PA6,
    1u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerComplementaryPin<Ch1>,
    TIM1,
    PA7,
    1u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch1>,
    TIM1,
    PA8,
    1u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch2>,
    TIM1,
    PA9,
    1u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerComplementaryPin<Ch2>,
    TIM1,
    PB0,
    1u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerComplementaryPin<Ch3>,
    TIM1,
    PB1,
    1u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::BreakInputPin<BkIn1>,
    TIM1,
    PB12,
    1u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerComplementaryPin<Ch1>,
    TIM1,
    PB13,
    1u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerComplementaryPin<Ch2>,
    TIM1,
    PB14,
    1u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerComplementaryPin<Ch3>,
    TIM1,
    PB15,
    1u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch1>,
    TIM10,
    PB8,
    3u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch1>,
    TIM11,
    PB9,
    3u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch1>,
    TIM2,
    PA0,
    1u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::ExternalTriggerPin,
    TIM2,
    PA0,
    1u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch2>,
    TIM2,
    PA1,
    1u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch1>,
    TIM2,
    PA15,
    1u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::ExternalTriggerPin,
    TIM2,
    PA15,
    1u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch3>,
    TIM2,
    PA2,
    1u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch4>,
    TIM2,
    PA3,
    1u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch1>,
    TIM2,
    PA5,
    1u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::ExternalTriggerPin,
    TIM2,
    PA5,
    1u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch3>,
    TIM2,
    PB10,
    1u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch2>,
    TIM2,
    PB3,
    1u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch1>,
    TIM3,
    PA6,
    2u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch2>,
    TIM3,
    PA7,
    2u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch3>,
    TIM3,
    PB0,
    2u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch4>,
    TIM3,
    PB1,
    2u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch1>,
    TIM3,
    PB4,
    2u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch2>,
    TIM3,
    PB5,
    2u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch1>,
    TIM3,
    PC6,
    2u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch2>,
    TIM3,
    PC7,
    2u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch3>,
    TIM3,
    PC8,
    2u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch4>,
    TIM3,
    PC9,
    2u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::ExternalTriggerPin,
    TIM3,
    PD2,
    2u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch1>,
    TIM4,
    PB6,
    2u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch2>,
    TIM4,
    PB7,
    2u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch3>,
    TIM4,
    PB8,
    2u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch4>,
    TIM4,
    PB9,
    2u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch1>,
    TIM5,
    PA0,
    2u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch2>,
    TIM5,
    PA1,
    2u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch3>,
    TIM5,
    PA2,
    2u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch4>,
    TIM5,
    PA3,
    2u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch1>,
    TIM9,
    PA2,
    3u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch2>,
    TIM9,
    PA3,
    3u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::RxPin,
    USART1,
    PA10,
    7u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::CtsPin,
    USART1,
    PA11,
    7u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::RtsPin,
    USART1,
    PA12,
    7u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::CkPin,
    USART1,
    PA8,
    7u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::TxPin,
    USART1,
    PA9,
    7u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::TxPin,
    USART1,
    PB6,
    7u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::RxPin,
    USART1,
    PB7,
    7u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::CtsPin,
    USART2,
    PA0,
    7u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::RtsPin,
    USART2,
    PA1,
    7u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::TxPin,
    USART2,
    PA2,
    7u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::RxPin,
    USART2,
    PA3,
    7u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::CkPin,
    USART2,
    PA4,
    7u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::TxPin,
    USART6,
    PA11,
    8u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::RxPin,
    USART6,
    PA12,
    8u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::TxPin,
    USART6,
    PC6,
    8u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::RxPin,
    USART6,
    PC7,
    8u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::CkPin,
    USART6,
    PC8,
    8u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(crate::usb::DmPin, USB_OTG_FS, PA11, 10u8);
pin_trait_impl!(crate::usb::DpPin, USB_OTG_FS, PA12, 10u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC1, TIM1_CH1, 0u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC1, TIM1_CH2, 1u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC1, TIM1_CH3, 2u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC1, TIM2_CH2, 3u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC1, TIM2_CH3, 4u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC1, TIM2_CH4, 5u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC1, TIM2_TRGO, 6u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC1, TIM3_CH1, 7u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC1, TIM3_TRGO, 8u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC1, TIM4_CH4, 9u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC1, TIM5_CH1, 10u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC1, TIM5_CH2, 11u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC1, TIM5_CH3, 12u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC1, TIM8_CH1, 13u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC1, TIM8_TRGO, 14u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC1, EXTI11_TRG, 15u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC1, TIM1_CH4, 0u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC1, TIM1_TRGO, 1u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC1, TIM2_CH1, 2u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC1, TIM2_TRGO, 3u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC1, TIM3_CH2, 4u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC1, TIM3_CH4, 5u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC1, TIM4_CH1, 6u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC1, TIM4_CH2, 7u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC1, TIM4_CH3, 8u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC1, TIM4_TRGO, 9u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC1, TIM5_CH4, 10u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC1, TIM5_TRGO, 11u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC1, TIM8_CH2, 12u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC1, TIM8_CH3, 13u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC1, TIM8_CH4, 14u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC1, EXTI15_TRG, 15u8);
dma_trait_impl!(crate::adc::RxDma, ADC1, DMA2_CH0, 0u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC1, DMA2_CH4, 0u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C1, DMA1_CH0, 1u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C1, DMA1_CH5, 1u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C1, DMA1_CH6, 1u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C1, DMA1_CH7, 1u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C2, DMA1_CH2, 7u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C2, DMA1_CH3, 7u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C2, DMA1_CH7, 7u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C3, DMA1_CH1, 1u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C3, DMA1_CH2, 3u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C3, DMA1_CH4, 3u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C3, DMA1_CH5, 6u8, {});
dma_trait_impl!(crate::sdmmc::SdmmcDma, SDIO, DMA2_CH3, 4u8, {});
dma_trait_impl!(crate::sdmmc::SdmmcDma, SDIO, DMA2_CH6, 4u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI1, DMA2_CH0, 3u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI1, DMA2_CH2, 3u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI1, DMA2_CH3, 3u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI1, DMA2_CH5, 3u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI2, DMA1_CH3, 0u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI2, DMA1_CH4, 0u8, {});
dma_trait_impl!(crate::spi::RxDmaExt, SPI2, DMA1_CH3, 3u8, {});
dma_trait_impl!(crate::spi::RxDmaExt, SPI2, DMA1_CH4, 2u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI3, DMA1_CH0, 0u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI3, DMA1_CH2, 0u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI3, DMA1_CH5, 0u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI3, DMA1_CH7, 0u8, {});
dma_trait_impl!(crate::spi::RxDmaExt, SPI3, DMA1_CH0, 3u8, {});
dma_trait_impl!(crate::spi::RxDmaExt, SPI3, DMA1_CH2, 2u8, {});
dma_trait_impl!(crate::spi::RxDmaExt, SPI3, DMA1_CH5, 2u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM1, DMA2_CH1, 6u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM1, DMA2_CH2, 6u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM1, DMA2_CH3, 6u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM1, DMA2_CH4, 6u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM1, DMA2_CH5, 6u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM1, DMA2_CH6, 0u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM1, DMA2_CH6, 0u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM1, DMA2_CH6, 0u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM2, DMA1_CH1, 3u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM2, DMA1_CH1, 3u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM2, DMA1_CH5, 3u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM2, DMA1_CH6, 3u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM2, DMA1_CH6, 3u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM2, DMA1_CH7, 3u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM2, DMA1_CH7, 3u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM3, DMA1_CH2, 5u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM3, DMA1_CH2, 5u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM3, DMA1_CH4, 5u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM3, DMA1_CH5, 5u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM3, DMA1_CH7, 5u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM4, DMA1_CH0, 2u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM4, DMA1_CH3, 2u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM4, DMA1_CH6, 2u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM4, DMA1_CH7, 2u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM5, DMA1_CH0, 6u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM5, DMA1_CH0, 6u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM5, DMA1_CH1, 6u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM5, DMA1_CH2, 6u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM5, DMA1_CH3, 6u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM5, DMA1_CH4, 6u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM5, DMA1_CH6, 6u8, {});
dma_trait_impl!(crate::usart::RxDma, USART1, DMA2_CH2, 4u8, {});
dma_trait_impl!(crate::usart::RxDma, USART1, DMA2_CH5, 4u8, {});
dma_trait_impl!(crate::usart::TxDma, USART1, DMA2_CH7, 4u8, {});
dma_trait_impl!(crate::usart::RxDma, USART2, DMA1_CH5, 4u8, {});
dma_trait_impl!(crate::usart::TxDma, USART2, DMA1_CH6, 4u8, {});
dma_trait_impl!(crate::usart::RxDma, USART6, DMA2_CH1, 5u8, {});
dma_trait_impl!(crate::usart::RxDma, USART6, DMA2_CH2, 5u8, {});
dma_trait_impl!(crate::usart::TxDma, USART6, DMA2_CH6, 5u8, {});
dma_trait_impl!(crate::usart::TxDma, USART6, DMA2_CH7, 5u8, {});
pub mod triggers {
    #[allow(non_camel_case_types)]
    pub struct EXTI11_TRG;
    #[allow(non_camel_case_types)]
    pub struct EXTI15_TRG;
    #[allow(non_camel_case_types)]
    pub struct TIM1_CH1;
    #[allow(non_camel_case_types)]
    pub struct TIM1_CH2;
    #[allow(non_camel_case_types)]
    pub struct TIM1_CH3;
    #[allow(non_camel_case_types)]
    pub struct TIM1_CH4;
    #[allow(non_camel_case_types)]
    pub struct TIM1_TRGO;
    #[allow(non_camel_case_types)]
    pub struct TIM2_CH1;
    #[allow(non_camel_case_types)]
    pub struct TIM2_CH2;
    #[allow(non_camel_case_types)]
    pub struct TIM2_CH3;
    #[allow(non_camel_case_types)]
    pub struct TIM2_CH4;
    #[allow(non_camel_case_types)]
    pub struct TIM2_TRGO;
    #[allow(non_camel_case_types)]
    pub struct TIM3_CH1;
    #[allow(non_camel_case_types)]
    pub struct TIM3_CH2;
    #[allow(non_camel_case_types)]
    pub struct TIM3_CH4;
    #[allow(non_camel_case_types)]
    pub struct TIM3_TRGO;
    #[allow(non_camel_case_types)]
    pub struct TIM4_CH1;
    #[allow(non_camel_case_types)]
    pub struct TIM4_CH2;
    #[allow(non_camel_case_types)]
    pub struct TIM4_CH3;
    #[allow(non_camel_case_types)]
    pub struct TIM4_CH4;
    #[allow(non_camel_case_types)]
    pub struct TIM4_TRGO;
    #[allow(non_camel_case_types)]
    pub struct TIM5_CH1;
    #[allow(non_camel_case_types)]
    pub struct TIM5_CH2;
    #[allow(non_camel_case_types)]
    pub struct TIM5_CH3;
    #[allow(non_camel_case_types)]
    pub struct TIM5_CH4;
    #[allow(non_camel_case_types)]
    pub struct TIM5_TRGO;
    #[allow(non_camel_case_types)]
    pub struct TIM8_CH1;
    #[allow(non_camel_case_types)]
    pub struct TIM8_CH2;
    #[allow(non_camel_case_types)]
    pub struct TIM8_CH3;
    #[allow(non_camel_case_types)]
    pub struct TIM8_CH4;
    #[allow(non_camel_case_types)]
    pub struct TIM8_TRGO;
}
impl crate::time::Prescaler for crate::pac::rcc::vals::Hpre {
    fn num(&self) -> u32 {
        match *self {
            crate::pac::rcc::vals::Hpre::Div1 => 1u32,
            crate::pac::rcc::vals::Hpre::Div128 => 128u32,
            crate::pac::rcc::vals::Hpre::Div16 => 16u32,
            crate::pac::rcc::vals::Hpre::Div2 => 2u32,
            crate::pac::rcc::vals::Hpre::Div256 => 256u32,
            crate::pac::rcc::vals::Hpre::Div4 => 4u32,
            crate::pac::rcc::vals::Hpre::Div512 => 512u32,
            crate::pac::rcc::vals::Hpre::Div64 => 64u32,
            crate::pac::rcc::vals::Hpre::Div8 => 8u32,
            #[allow(unreachable_patterns)]
            _ => unreachable!(),
        }
    }
    fn denom(&self) -> u32 {
        match *self {
            crate::pac::rcc::vals::Hpre::Div1 => 1u32,
            crate::pac::rcc::vals::Hpre::Div128 => 1u32,
            crate::pac::rcc::vals::Hpre::Div16 => 1u32,
            crate::pac::rcc::vals::Hpre::Div2 => 1u32,
            crate::pac::rcc::vals::Hpre::Div256 => 1u32,
            crate::pac::rcc::vals::Hpre::Div4 => 1u32,
            crate::pac::rcc::vals::Hpre::Div512 => 1u32,
            crate::pac::rcc::vals::Hpre::Div64 => 1u32,
            crate::pac::rcc::vals::Hpre::Div8 => 1u32,
            #[allow(unreachable_patterns)]
            _ => unreachable!(),
        }
    }
}
impl crate::time::Prescaler for crate::pac::rcc::vals::Mcopre {
    fn num(&self) -> u32 {
        match *self {
            crate::pac::rcc::vals::Mcopre::Div1 => 1u32,
            crate::pac::rcc::vals::Mcopre::Div2 => 2u32,
            crate::pac::rcc::vals::Mcopre::Div3 => 3u32,
            crate::pac::rcc::vals::Mcopre::Div4 => 4u32,
            crate::pac::rcc::vals::Mcopre::Div5 => 5u32,
            #[allow(unreachable_patterns)]
            _ => unreachable!(),
        }
    }
    fn denom(&self) -> u32 {
        match *self {
            crate::pac::rcc::vals::Mcopre::Div1 => 1u32,
            crate::pac::rcc::vals::Mcopre::Div2 => 1u32,
            crate::pac::rcc::vals::Mcopre::Div3 => 1u32,
            crate::pac::rcc::vals::Mcopre::Div4 => 1u32,
            crate::pac::rcc::vals::Mcopre::Div5 => 1u32,
            #[allow(unreachable_patterns)]
            _ => unreachable!(),
        }
    }
}
impl crate::time::Prescaler for crate::pac::rcc::vals::Pllm {
    fn num(&self) -> u32 {
        match *self {
            crate::pac::rcc::vals::Pllm::Div10 => 10u32,
            crate::pac::rcc::vals::Pllm::Div11 => 11u32,
            crate::pac::rcc::vals::Pllm::Div12 => 12u32,
            crate::pac::rcc::vals::Pllm::Div13 => 13u32,
            crate::pac::rcc::vals::Pllm::Div14 => 14u32,
            crate::pac::rcc::vals::Pllm::Div15 => 15u32,
            crate::pac::rcc::vals::Pllm::Div16 => 16u32,
            crate::pac::rcc::vals::Pllm::Div17 => 17u32,
            crate::pac::rcc::vals::Pllm::Div18 => 18u32,
            crate::pac::rcc::vals::Pllm::Div19 => 19u32,
            crate::pac::rcc::vals::Pllm::Div2 => 2u32,
            crate::pac::rcc::vals::Pllm::Div20 => 20u32,
            crate::pac::rcc::vals::Pllm::Div21 => 21u32,
            crate::pac::rcc::vals::Pllm::Div22 => 22u32,
            crate::pac::rcc::vals::Pllm::Div23 => 23u32,
            crate::pac::rcc::vals::Pllm::Div24 => 24u32,
            crate::pac::rcc::vals::Pllm::Div25 => 25u32,
            crate::pac::rcc::vals::Pllm::Div26 => 26u32,
            crate::pac::rcc::vals::Pllm::Div27 => 27u32,
            crate::pac::rcc::vals::Pllm::Div28 => 28u32,
            crate::pac::rcc::vals::Pllm::Div29 => 29u32,
            crate::pac::rcc::vals::Pllm::Div3 => 3u32,
            crate::pac::rcc::vals::Pllm::Div30 => 30u32,
            crate::pac::rcc::vals::Pllm::Div31 => 31u32,
            crate::pac::rcc::vals::Pllm::Div32 => 32u32,
            crate::pac::rcc::vals::Pllm::Div33 => 33u32,
            crate::pac::rcc::vals::Pllm::Div34 => 34u32,
            crate::pac::rcc::vals::Pllm::Div35 => 35u32,
            crate::pac::rcc::vals::Pllm::Div36 => 36u32,
            crate::pac::rcc::vals::Pllm::Div37 => 37u32,
            crate::pac::rcc::vals::Pllm::Div38 => 38u32,
            crate::pac::rcc::vals::Pllm::Div39 => 39u32,
            crate::pac::rcc::vals::Pllm::Div4 => 4u32,
            crate::pac::rcc::vals::Pllm::Div40 => 40u32,
            crate::pac::rcc::vals::Pllm::Div41 => 41u32,
            crate::pac::rcc::vals::Pllm::Div42 => 42u32,
            crate::pac::rcc::vals::Pllm::Div43 => 43u32,
            crate::pac::rcc::vals::Pllm::Div44 => 44u32,
            crate::pac::rcc::vals::Pllm::Div45 => 45u32,
            crate::pac::rcc::vals::Pllm::Div46 => 46u32,
            crate::pac::rcc::vals::Pllm::Div47 => 47u32,
            crate::pac::rcc::vals::Pllm::Div48 => 48u32,
            crate::pac::rcc::vals::Pllm::Div49 => 49u32,
            crate::pac::rcc::vals::Pllm::Div5 => 5u32,
            crate::pac::rcc::vals::Pllm::Div50 => 50u32,
            crate::pac::rcc::vals::Pllm::Div51 => 51u32,
            crate::pac::rcc::vals::Pllm::Div52 => 52u32,
            crate::pac::rcc::vals::Pllm::Div53 => 53u32,
            crate::pac::rcc::vals::Pllm::Div54 => 54u32,
            crate::pac::rcc::vals::Pllm::Div55 => 55u32,
            crate::pac::rcc::vals::Pllm::Div56 => 56u32,
            crate::pac::rcc::vals::Pllm::Div57 => 57u32,
            crate::pac::rcc::vals::Pllm::Div58 => 58u32,
            crate::pac::rcc::vals::Pllm::Div59 => 59u32,
            crate::pac::rcc::vals::Pllm::Div6 => 6u32,
            crate::pac::rcc::vals::Pllm::Div60 => 60u32,
            crate::pac::rcc::vals::Pllm::Div61 => 61u32,
            crate::pac::rcc::vals::Pllm::Div62 => 62u32,
            crate::pac::rcc::vals::Pllm::Div63 => 63u32,
            crate::pac::rcc::vals::Pllm::Div7 => 7u32,
            crate::pac::rcc::vals::Pllm::Div8 => 8u32,
            crate::pac::rcc::vals::Pllm::Div9 => 9u32,
            #[allow(unreachable_patterns)]
            _ => unreachable!(),
        }
    }
    fn denom(&self) -> u32 {
        match *self {
            crate::pac::rcc::vals::Pllm::Div10 => 1u32,
            crate::pac::rcc::vals::Pllm::Div11 => 1u32,
            crate::pac::rcc::vals::Pllm::Div12 => 1u32,
            crate::pac::rcc::vals::Pllm::Div13 => 1u32,
            crate::pac::rcc::vals::Pllm::Div14 => 1u32,
            crate::pac::rcc::vals::Pllm::Div15 => 1u32,
            crate::pac::rcc::vals::Pllm::Div16 => 1u32,
            crate::pac::rcc::vals::Pllm::Div17 => 1u32,
            crate::pac::rcc::vals::Pllm::Div18 => 1u32,
            crate::pac::rcc::vals::Pllm::Div19 => 1u32,
            crate::pac::rcc::vals::Pllm::Div2 => 1u32,
            crate::pac::rcc::vals::Pllm::Div20 => 1u32,
            crate::pac::rcc::vals::Pllm::Div21 => 1u32,
            crate::pac::rcc::vals::Pllm::Div22 => 1u32,
            crate::pac::rcc::vals::Pllm::Div23 => 1u32,
            crate::pac::rcc::vals::Pllm::Div24 => 1u32,
            crate::pac::rcc::vals::Pllm::Div25 => 1u32,
            crate::pac::rcc::vals::Pllm::Div26 => 1u32,
            crate::pac::rcc::vals::Pllm::Div27 => 1u32,
            crate::pac::rcc::vals::Pllm::Div28 => 1u32,
            crate::pac::rcc::vals::Pllm::Div29 => 1u32,
            crate::pac::rcc::vals::Pllm::Div3 => 1u32,
            crate::pac::rcc::vals::Pllm::Div30 => 1u32,
            crate::pac::rcc::vals::Pllm::Div31 => 1u32,
            crate::pac::rcc::vals::Pllm::Div32 => 1u32,
            crate::pac::rcc::vals::Pllm::Div33 => 1u32,
            crate::pac::rcc::vals::Pllm::Div34 => 1u32,
            crate::pac::rcc::vals::Pllm::Div35 => 1u32,
            crate::pac::rcc::vals::Pllm::Div36 => 1u32,
            crate::pac::rcc::vals::Pllm::Div37 => 1u32,
            crate::pac::rcc::vals::Pllm::Div38 => 1u32,
            crate::pac::rcc::vals::Pllm::Div39 => 1u32,
            crate::pac::rcc::vals::Pllm::Div4 => 1u32,
            crate::pac::rcc::vals::Pllm::Div40 => 1u32,
            crate::pac::rcc::vals::Pllm::Div41 => 1u32,
            crate::pac::rcc::vals::Pllm::Div42 => 1u32,
            crate::pac::rcc::vals::Pllm::Div43 => 1u32,
            crate::pac::rcc::vals::Pllm::Div44 => 1u32,
            crate::pac::rcc::vals::Pllm::Div45 => 1u32,
            crate::pac::rcc::vals::Pllm::Div46 => 1u32,
            crate::pac::rcc::vals::Pllm::Div47 => 1u32,
            crate::pac::rcc::vals::Pllm::Div48 => 1u32,
            crate::pac::rcc::vals::Pllm::Div49 => 1u32,
            crate::pac::rcc::vals::Pllm::Div5 => 1u32,
            crate::pac::rcc::vals::Pllm::Div50 => 1u32,
            crate::pac::rcc::vals::Pllm::Div51 => 1u32,
            crate::pac::rcc::vals::Pllm::Div52 => 1u32,
            crate::pac::rcc::vals::Pllm::Div53 => 1u32,
            crate::pac::rcc::vals::Pllm::Div54 => 1u32,
            crate::pac::rcc::vals::Pllm::Div55 => 1u32,
            crate::pac::rcc::vals::Pllm::Div56 => 1u32,
            crate::pac::rcc::vals::Pllm::Div57 => 1u32,
            crate::pac::rcc::vals::Pllm::Div58 => 1u32,
            crate::pac::rcc::vals::Pllm::Div59 => 1u32,
            crate::pac::rcc::vals::Pllm::Div6 => 1u32,
            crate::pac::rcc::vals::Pllm::Div60 => 1u32,
            crate::pac::rcc::vals::Pllm::Div61 => 1u32,
            crate::pac::rcc::vals::Pllm::Div62 => 1u32,
            crate::pac::rcc::vals::Pllm::Div63 => 1u32,
            crate::pac::rcc::vals::Pllm::Div7 => 1u32,
            crate::pac::rcc::vals::Pllm::Div8 => 1u32,
            crate::pac::rcc::vals::Pllm::Div9 => 1u32,
            #[allow(unreachable_patterns)]
            _ => unreachable!(),
        }
    }
}
impl crate::time::Prescaler for crate::pac::rcc::vals::Plln {
    fn num(&self) -> u32 {
        match *self {
            crate::pac::rcc::vals::Plln::Mul100 => 100u32,
            crate::pac::rcc::vals::Plln::Mul101 => 101u32,
            crate::pac::rcc::vals::Plln::Mul102 => 102u32,
            crate::pac::rcc::vals::Plln::Mul103 => 103u32,
            crate::pac::rcc::vals::Plln::Mul104 => 104u32,
            crate::pac::rcc::vals::Plln::Mul105 => 105u32,
            crate::pac::rcc::vals::Plln::Mul106 => 106u32,
            crate::pac::rcc::vals::Plln::Mul107 => 107u32,
            crate::pac::rcc::vals::Plln::Mul108 => 108u32,
            crate::pac::rcc::vals::Plln::Mul109 => 109u32,
            crate::pac::rcc::vals::Plln::Mul110 => 110u32,
            crate::pac::rcc::vals::Plln::Mul111 => 111u32,
            crate::pac::rcc::vals::Plln::Mul112 => 112u32,
            crate::pac::rcc::vals::Plln::Mul113 => 113u32,
            crate::pac::rcc::vals::Plln::Mul114 => 114u32,
            crate::pac::rcc::vals::Plln::Mul115 => 115u32,
            crate::pac::rcc::vals::Plln::Mul116 => 116u32,
            crate::pac::rcc::vals::Plln::Mul117 => 117u32,
            crate::pac::rcc::vals::Plln::Mul118 => 118u32,
            crate::pac::rcc::vals::Plln::Mul119 => 119u32,
            crate::pac::rcc::vals::Plln::Mul120 => 120u32,
            crate::pac::rcc::vals::Plln::Mul121 => 121u32,
            crate::pac::rcc::vals::Plln::Mul122 => 122u32,
            crate::pac::rcc::vals::Plln::Mul123 => 123u32,
            crate::pac::rcc::vals::Plln::Mul124 => 124u32,
            crate::pac::rcc::vals::Plln::Mul125 => 125u32,
            crate::pac::rcc::vals::Plln::Mul126 => 126u32,
            crate::pac::rcc::vals::Plln::Mul127 => 127u32,
            crate::pac::rcc::vals::Plln::Mul128 => 128u32,
            crate::pac::rcc::vals::Plln::Mul129 => 129u32,
            crate::pac::rcc::vals::Plln::Mul130 => 130u32,
            crate::pac::rcc::vals::Plln::Mul131 => 131u32,
            crate::pac::rcc::vals::Plln::Mul132 => 132u32,
            crate::pac::rcc::vals::Plln::Mul133 => 133u32,
            crate::pac::rcc::vals::Plln::Mul134 => 134u32,
            crate::pac::rcc::vals::Plln::Mul135 => 135u32,
            crate::pac::rcc::vals::Plln::Mul136 => 136u32,
            crate::pac::rcc::vals::Plln::Mul137 => 137u32,
            crate::pac::rcc::vals::Plln::Mul138 => 138u32,
            crate::pac::rcc::vals::Plln::Mul139 => 139u32,
            crate::pac::rcc::vals::Plln::Mul140 => 140u32,
            crate::pac::rcc::vals::Plln::Mul141 => 141u32,
            crate::pac::rcc::vals::Plln::Mul142 => 142u32,
            crate::pac::rcc::vals::Plln::Mul143 => 143u32,
            crate::pac::rcc::vals::Plln::Mul144 => 144u32,
            crate::pac::rcc::vals::Plln::Mul145 => 145u32,
            crate::pac::rcc::vals::Plln::Mul146 => 146u32,
            crate::pac::rcc::vals::Plln::Mul147 => 147u32,
            crate::pac::rcc::vals::Plln::Mul148 => 148u32,
            crate::pac::rcc::vals::Plln::Mul149 => 149u32,
            crate::pac::rcc::vals::Plln::Mul150 => 150u32,
            crate::pac::rcc::vals::Plln::Mul151 => 151u32,
            crate::pac::rcc::vals::Plln::Mul152 => 152u32,
            crate::pac::rcc::vals::Plln::Mul153 => 153u32,
            crate::pac::rcc::vals::Plln::Mul154 => 154u32,
            crate::pac::rcc::vals::Plln::Mul155 => 155u32,
            crate::pac::rcc::vals::Plln::Mul156 => 156u32,
            crate::pac::rcc::vals::Plln::Mul157 => 157u32,
            crate::pac::rcc::vals::Plln::Mul158 => 158u32,
            crate::pac::rcc::vals::Plln::Mul159 => 159u32,
            crate::pac::rcc::vals::Plln::Mul160 => 160u32,
            crate::pac::rcc::vals::Plln::Mul161 => 161u32,
            crate::pac::rcc::vals::Plln::Mul162 => 162u32,
            crate::pac::rcc::vals::Plln::Mul163 => 163u32,
            crate::pac::rcc::vals::Plln::Mul164 => 164u32,
            crate::pac::rcc::vals::Plln::Mul165 => 165u32,
            crate::pac::rcc::vals::Plln::Mul166 => 166u32,
            crate::pac::rcc::vals::Plln::Mul167 => 167u32,
            crate::pac::rcc::vals::Plln::Mul168 => 168u32,
            crate::pac::rcc::vals::Plln::Mul169 => 169u32,
            crate::pac::rcc::vals::Plln::Mul170 => 170u32,
            crate::pac::rcc::vals::Plln::Mul171 => 171u32,
            crate::pac::rcc::vals::Plln::Mul172 => 172u32,
            crate::pac::rcc::vals::Plln::Mul173 => 173u32,
            crate::pac::rcc::vals::Plln::Mul174 => 174u32,
            crate::pac::rcc::vals::Plln::Mul175 => 175u32,
            crate::pac::rcc::vals::Plln::Mul176 => 176u32,
            crate::pac::rcc::vals::Plln::Mul177 => 177u32,
            crate::pac::rcc::vals::Plln::Mul178 => 178u32,
            crate::pac::rcc::vals::Plln::Mul179 => 179u32,
            crate::pac::rcc::vals::Plln::Mul180 => 180u32,
            crate::pac::rcc::vals::Plln::Mul181 => 181u32,
            crate::pac::rcc::vals::Plln::Mul182 => 182u32,
            crate::pac::rcc::vals::Plln::Mul183 => 183u32,
            crate::pac::rcc::vals::Plln::Mul184 => 184u32,
            crate::pac::rcc::vals::Plln::Mul185 => 185u32,
            crate::pac::rcc::vals::Plln::Mul186 => 186u32,
            crate::pac::rcc::vals::Plln::Mul187 => 187u32,
            crate::pac::rcc::vals::Plln::Mul188 => 188u32,
            crate::pac::rcc::vals::Plln::Mul189 => 189u32,
            crate::pac::rcc::vals::Plln::Mul190 => 190u32,
            crate::pac::rcc::vals::Plln::Mul191 => 191u32,
            crate::pac::rcc::vals::Plln::Mul192 => 192u32,
            crate::pac::rcc::vals::Plln::Mul193 => 193u32,
            crate::pac::rcc::vals::Plln::Mul194 => 194u32,
            crate::pac::rcc::vals::Plln::Mul195 => 195u32,
            crate::pac::rcc::vals::Plln::Mul196 => 196u32,
            crate::pac::rcc::vals::Plln::Mul197 => 197u32,
            crate::pac::rcc::vals::Plln::Mul198 => 198u32,
            crate::pac::rcc::vals::Plln::Mul199 => 199u32,
            crate::pac::rcc::vals::Plln::Mul200 => 200u32,
            crate::pac::rcc::vals::Plln::Mul201 => 201u32,
            crate::pac::rcc::vals::Plln::Mul202 => 202u32,
            crate::pac::rcc::vals::Plln::Mul203 => 203u32,
            crate::pac::rcc::vals::Plln::Mul204 => 204u32,
            crate::pac::rcc::vals::Plln::Mul205 => 205u32,
            crate::pac::rcc::vals::Plln::Mul206 => 206u32,
            crate::pac::rcc::vals::Plln::Mul207 => 207u32,
            crate::pac::rcc::vals::Plln::Mul208 => 208u32,
            crate::pac::rcc::vals::Plln::Mul209 => 209u32,
            crate::pac::rcc::vals::Plln::Mul210 => 210u32,
            crate::pac::rcc::vals::Plln::Mul211 => 211u32,
            crate::pac::rcc::vals::Plln::Mul212 => 212u32,
            crate::pac::rcc::vals::Plln::Mul213 => 213u32,
            crate::pac::rcc::vals::Plln::Mul214 => 214u32,
            crate::pac::rcc::vals::Plln::Mul215 => 215u32,
            crate::pac::rcc::vals::Plln::Mul216 => 216u32,
            crate::pac::rcc::vals::Plln::Mul217 => 217u32,
            crate::pac::rcc::vals::Plln::Mul218 => 218u32,
            crate::pac::rcc::vals::Plln::Mul219 => 219u32,
            crate::pac::rcc::vals::Plln::Mul220 => 220u32,
            crate::pac::rcc::vals::Plln::Mul221 => 221u32,
            crate::pac::rcc::vals::Plln::Mul222 => 222u32,
            crate::pac::rcc::vals::Plln::Mul223 => 223u32,
            crate::pac::rcc::vals::Plln::Mul224 => 224u32,
            crate::pac::rcc::vals::Plln::Mul225 => 225u32,
            crate::pac::rcc::vals::Plln::Mul226 => 226u32,
            crate::pac::rcc::vals::Plln::Mul227 => 227u32,
            crate::pac::rcc::vals::Plln::Mul228 => 228u32,
            crate::pac::rcc::vals::Plln::Mul229 => 229u32,
            crate::pac::rcc::vals::Plln::Mul230 => 230u32,
            crate::pac::rcc::vals::Plln::Mul231 => 231u32,
            crate::pac::rcc::vals::Plln::Mul232 => 232u32,
            crate::pac::rcc::vals::Plln::Mul233 => 233u32,
            crate::pac::rcc::vals::Plln::Mul234 => 234u32,
            crate::pac::rcc::vals::Plln::Mul235 => 235u32,
            crate::pac::rcc::vals::Plln::Mul236 => 236u32,
            crate::pac::rcc::vals::Plln::Mul237 => 237u32,
            crate::pac::rcc::vals::Plln::Mul238 => 238u32,
            crate::pac::rcc::vals::Plln::Mul239 => 239u32,
            crate::pac::rcc::vals::Plln::Mul240 => 240u32,
            crate::pac::rcc::vals::Plln::Mul241 => 241u32,
            crate::pac::rcc::vals::Plln::Mul242 => 242u32,
            crate::pac::rcc::vals::Plln::Mul243 => 243u32,
            crate::pac::rcc::vals::Plln::Mul244 => 244u32,
            crate::pac::rcc::vals::Plln::Mul245 => 245u32,
            crate::pac::rcc::vals::Plln::Mul246 => 246u32,
            crate::pac::rcc::vals::Plln::Mul247 => 247u32,
            crate::pac::rcc::vals::Plln::Mul248 => 248u32,
            crate::pac::rcc::vals::Plln::Mul249 => 249u32,
            crate::pac::rcc::vals::Plln::Mul250 => 250u32,
            crate::pac::rcc::vals::Plln::Mul251 => 251u32,
            crate::pac::rcc::vals::Plln::Mul252 => 252u32,
            crate::pac::rcc::vals::Plln::Mul253 => 253u32,
            crate::pac::rcc::vals::Plln::Mul254 => 254u32,
            crate::pac::rcc::vals::Plln::Mul255 => 255u32,
            crate::pac::rcc::vals::Plln::Mul256 => 256u32,
            crate::pac::rcc::vals::Plln::Mul257 => 257u32,
            crate::pac::rcc::vals::Plln::Mul258 => 258u32,
            crate::pac::rcc::vals::Plln::Mul259 => 259u32,
            crate::pac::rcc::vals::Plln::Mul260 => 260u32,
            crate::pac::rcc::vals::Plln::Mul261 => 261u32,
            crate::pac::rcc::vals::Plln::Mul262 => 262u32,
            crate::pac::rcc::vals::Plln::Mul263 => 263u32,
            crate::pac::rcc::vals::Plln::Mul264 => 264u32,
            crate::pac::rcc::vals::Plln::Mul265 => 265u32,
            crate::pac::rcc::vals::Plln::Mul266 => 266u32,
            crate::pac::rcc::vals::Plln::Mul267 => 267u32,
            crate::pac::rcc::vals::Plln::Mul268 => 268u32,
            crate::pac::rcc::vals::Plln::Mul269 => 269u32,
            crate::pac::rcc::vals::Plln::Mul270 => 270u32,
            crate::pac::rcc::vals::Plln::Mul271 => 271u32,
            crate::pac::rcc::vals::Plln::Mul272 => 272u32,
            crate::pac::rcc::vals::Plln::Mul273 => 273u32,
            crate::pac::rcc::vals::Plln::Mul274 => 274u32,
            crate::pac::rcc::vals::Plln::Mul275 => 275u32,
            crate::pac::rcc::vals::Plln::Mul276 => 276u32,
            crate::pac::rcc::vals::Plln::Mul277 => 277u32,
            crate::pac::rcc::vals::Plln::Mul278 => 278u32,
            crate::pac::rcc::vals::Plln::Mul279 => 279u32,
            crate::pac::rcc::vals::Plln::Mul280 => 280u32,
            crate::pac::rcc::vals::Plln::Mul281 => 281u32,
            crate::pac::rcc::vals::Plln::Mul282 => 282u32,
            crate::pac::rcc::vals::Plln::Mul283 => 283u32,
            crate::pac::rcc::vals::Plln::Mul284 => 284u32,
            crate::pac::rcc::vals::Plln::Mul285 => 285u32,
            crate::pac::rcc::vals::Plln::Mul286 => 286u32,
            crate::pac::rcc::vals::Plln::Mul287 => 287u32,
            crate::pac::rcc::vals::Plln::Mul288 => 288u32,
            crate::pac::rcc::vals::Plln::Mul289 => 289u32,
            crate::pac::rcc::vals::Plln::Mul290 => 290u32,
            crate::pac::rcc::vals::Plln::Mul291 => 291u32,
            crate::pac::rcc::vals::Plln::Mul292 => 292u32,
            crate::pac::rcc::vals::Plln::Mul293 => 293u32,
            crate::pac::rcc::vals::Plln::Mul294 => 294u32,
            crate::pac::rcc::vals::Plln::Mul295 => 295u32,
            crate::pac::rcc::vals::Plln::Mul296 => 296u32,
            crate::pac::rcc::vals::Plln::Mul297 => 297u32,
            crate::pac::rcc::vals::Plln::Mul298 => 298u32,
            crate::pac::rcc::vals::Plln::Mul299 => 299u32,
            crate::pac::rcc::vals::Plln::Mul300 => 300u32,
            crate::pac::rcc::vals::Plln::Mul301 => 301u32,
            crate::pac::rcc::vals::Plln::Mul302 => 302u32,
            crate::pac::rcc::vals::Plln::Mul303 => 303u32,
            crate::pac::rcc::vals::Plln::Mul304 => 304u32,
            crate::pac::rcc::vals::Plln::Mul305 => 305u32,
            crate::pac::rcc::vals::Plln::Mul306 => 306u32,
            crate::pac::rcc::vals::Plln::Mul307 => 307u32,
            crate::pac::rcc::vals::Plln::Mul308 => 308u32,
            crate::pac::rcc::vals::Plln::Mul309 => 309u32,
            crate::pac::rcc::vals::Plln::Mul310 => 310u32,
            crate::pac::rcc::vals::Plln::Mul311 => 311u32,
            crate::pac::rcc::vals::Plln::Mul312 => 312u32,
            crate::pac::rcc::vals::Plln::Mul313 => 313u32,
            crate::pac::rcc::vals::Plln::Mul314 => 314u32,
            crate::pac::rcc::vals::Plln::Mul315 => 315u32,
            crate::pac::rcc::vals::Plln::Mul316 => 316u32,
            crate::pac::rcc::vals::Plln::Mul317 => 317u32,
            crate::pac::rcc::vals::Plln::Mul318 => 318u32,
            crate::pac::rcc::vals::Plln::Mul319 => 319u32,
            crate::pac::rcc::vals::Plln::Mul320 => 320u32,
            crate::pac::rcc::vals::Plln::Mul321 => 321u32,
            crate::pac::rcc::vals::Plln::Mul322 => 322u32,
            crate::pac::rcc::vals::Plln::Mul323 => 323u32,
            crate::pac::rcc::vals::Plln::Mul324 => 324u32,
            crate::pac::rcc::vals::Plln::Mul325 => 325u32,
            crate::pac::rcc::vals::Plln::Mul326 => 326u32,
            crate::pac::rcc::vals::Plln::Mul327 => 327u32,
            crate::pac::rcc::vals::Plln::Mul328 => 328u32,
            crate::pac::rcc::vals::Plln::Mul329 => 329u32,
            crate::pac::rcc::vals::Plln::Mul330 => 330u32,
            crate::pac::rcc::vals::Plln::Mul331 => 331u32,
            crate::pac::rcc::vals::Plln::Mul332 => 332u32,
            crate::pac::rcc::vals::Plln::Mul333 => 333u32,
            crate::pac::rcc::vals::Plln::Mul334 => 334u32,
            crate::pac::rcc::vals::Plln::Mul335 => 335u32,
            crate::pac::rcc::vals::Plln::Mul336 => 336u32,
            crate::pac::rcc::vals::Plln::Mul337 => 337u32,
            crate::pac::rcc::vals::Plln::Mul338 => 338u32,
            crate::pac::rcc::vals::Plln::Mul339 => 339u32,
            crate::pac::rcc::vals::Plln::Mul340 => 340u32,
            crate::pac::rcc::vals::Plln::Mul341 => 341u32,
            crate::pac::rcc::vals::Plln::Mul342 => 342u32,
            crate::pac::rcc::vals::Plln::Mul343 => 343u32,
            crate::pac::rcc::vals::Plln::Mul344 => 344u32,
            crate::pac::rcc::vals::Plln::Mul345 => 345u32,
            crate::pac::rcc::vals::Plln::Mul346 => 346u32,
            crate::pac::rcc::vals::Plln::Mul347 => 347u32,
            crate::pac::rcc::vals::Plln::Mul348 => 348u32,
            crate::pac::rcc::vals::Plln::Mul349 => 349u32,
            crate::pac::rcc::vals::Plln::Mul350 => 350u32,
            crate::pac::rcc::vals::Plln::Mul351 => 351u32,
            crate::pac::rcc::vals::Plln::Mul352 => 352u32,
            crate::pac::rcc::vals::Plln::Mul353 => 353u32,
            crate::pac::rcc::vals::Plln::Mul354 => 354u32,
            crate::pac::rcc::vals::Plln::Mul355 => 355u32,
            crate::pac::rcc::vals::Plln::Mul356 => 356u32,
            crate::pac::rcc::vals::Plln::Mul357 => 357u32,
            crate::pac::rcc::vals::Plln::Mul358 => 358u32,
            crate::pac::rcc::vals::Plln::Mul359 => 359u32,
            crate::pac::rcc::vals::Plln::Mul360 => 360u32,
            crate::pac::rcc::vals::Plln::Mul361 => 361u32,
            crate::pac::rcc::vals::Plln::Mul362 => 362u32,
            crate::pac::rcc::vals::Plln::Mul363 => 363u32,
            crate::pac::rcc::vals::Plln::Mul364 => 364u32,
            crate::pac::rcc::vals::Plln::Mul365 => 365u32,
            crate::pac::rcc::vals::Plln::Mul366 => 366u32,
            crate::pac::rcc::vals::Plln::Mul367 => 367u32,
            crate::pac::rcc::vals::Plln::Mul368 => 368u32,
            crate::pac::rcc::vals::Plln::Mul369 => 369u32,
            crate::pac::rcc::vals::Plln::Mul370 => 370u32,
            crate::pac::rcc::vals::Plln::Mul371 => 371u32,
            crate::pac::rcc::vals::Plln::Mul372 => 372u32,
            crate::pac::rcc::vals::Plln::Mul373 => 373u32,
            crate::pac::rcc::vals::Plln::Mul374 => 374u32,
            crate::pac::rcc::vals::Plln::Mul375 => 375u32,
            crate::pac::rcc::vals::Plln::Mul376 => 376u32,
            crate::pac::rcc::vals::Plln::Mul377 => 377u32,
            crate::pac::rcc::vals::Plln::Mul378 => 378u32,
            crate::pac::rcc::vals::Plln::Mul379 => 379u32,
            crate::pac::rcc::vals::Plln::Mul380 => 380u32,
            crate::pac::rcc::vals::Plln::Mul381 => 381u32,
            crate::pac::rcc::vals::Plln::Mul382 => 382u32,
            crate::pac::rcc::vals::Plln::Mul383 => 383u32,
            crate::pac::rcc::vals::Plln::Mul384 => 384u32,
            crate::pac::rcc::vals::Plln::Mul385 => 385u32,
            crate::pac::rcc::vals::Plln::Mul386 => 386u32,
            crate::pac::rcc::vals::Plln::Mul387 => 387u32,
            crate::pac::rcc::vals::Plln::Mul388 => 388u32,
            crate::pac::rcc::vals::Plln::Mul389 => 389u32,
            crate::pac::rcc::vals::Plln::Mul390 => 390u32,
            crate::pac::rcc::vals::Plln::Mul391 => 391u32,
            crate::pac::rcc::vals::Plln::Mul392 => 392u32,
            crate::pac::rcc::vals::Plln::Mul393 => 393u32,
            crate::pac::rcc::vals::Plln::Mul394 => 394u32,
            crate::pac::rcc::vals::Plln::Mul395 => 395u32,
            crate::pac::rcc::vals::Plln::Mul396 => 396u32,
            crate::pac::rcc::vals::Plln::Mul397 => 397u32,
            crate::pac::rcc::vals::Plln::Mul398 => 398u32,
            crate::pac::rcc::vals::Plln::Mul399 => 399u32,
            crate::pac::rcc::vals::Plln::Mul400 => 400u32,
            crate::pac::rcc::vals::Plln::Mul401 => 401u32,
            crate::pac::rcc::vals::Plln::Mul402 => 402u32,
            crate::pac::rcc::vals::Plln::Mul403 => 403u32,
            crate::pac::rcc::vals::Plln::Mul404 => 404u32,
            crate::pac::rcc::vals::Plln::Mul405 => 405u32,
            crate::pac::rcc::vals::Plln::Mul406 => 406u32,
            crate::pac::rcc::vals::Plln::Mul407 => 407u32,
            crate::pac::rcc::vals::Plln::Mul408 => 408u32,
            crate::pac::rcc::vals::Plln::Mul409 => 409u32,
            crate::pac::rcc::vals::Plln::Mul410 => 410u32,
            crate::pac::rcc::vals::Plln::Mul411 => 411u32,
            crate::pac::rcc::vals::Plln::Mul412 => 412u32,
            crate::pac::rcc::vals::Plln::Mul413 => 413u32,
            crate::pac::rcc::vals::Plln::Mul414 => 414u32,
            crate::pac::rcc::vals::Plln::Mul415 => 415u32,
            crate::pac::rcc::vals::Plln::Mul416 => 416u32,
            crate::pac::rcc::vals::Plln::Mul417 => 417u32,
            crate::pac::rcc::vals::Plln::Mul418 => 418u32,
            crate::pac::rcc::vals::Plln::Mul419 => 419u32,
            crate::pac::rcc::vals::Plln::Mul420 => 420u32,
            crate::pac::rcc::vals::Plln::Mul421 => 421u32,
            crate::pac::rcc::vals::Plln::Mul422 => 422u32,
            crate::pac::rcc::vals::Plln::Mul423 => 423u32,
            crate::pac::rcc::vals::Plln::Mul424 => 424u32,
            crate::pac::rcc::vals::Plln::Mul425 => 425u32,
            crate::pac::rcc::vals::Plln::Mul426 => 426u32,
            crate::pac::rcc::vals::Plln::Mul427 => 427u32,
            crate::pac::rcc::vals::Plln::Mul428 => 428u32,
            crate::pac::rcc::vals::Plln::Mul429 => 429u32,
            crate::pac::rcc::vals::Plln::Mul430 => 430u32,
            crate::pac::rcc::vals::Plln::Mul431 => 431u32,
            crate::pac::rcc::vals::Plln::Mul432 => 432u32,
            crate::pac::rcc::vals::Plln::Mul50 => 50u32,
            crate::pac::rcc::vals::Plln::Mul51 => 51u32,
            crate::pac::rcc::vals::Plln::Mul52 => 52u32,
            crate::pac::rcc::vals::Plln::Mul53 => 53u32,
            crate::pac::rcc::vals::Plln::Mul54 => 54u32,
            crate::pac::rcc::vals::Plln::Mul55 => 55u32,
            crate::pac::rcc::vals::Plln::Mul56 => 56u32,
            crate::pac::rcc::vals::Plln::Mul57 => 57u32,
            crate::pac::rcc::vals::Plln::Mul58 => 58u32,
            crate::pac::rcc::vals::Plln::Mul59 => 59u32,
            crate::pac::rcc::vals::Plln::Mul60 => 60u32,
            crate::pac::rcc::vals::Plln::Mul61 => 61u32,
            crate::pac::rcc::vals::Plln::Mul62 => 62u32,
            crate::pac::rcc::vals::Plln::Mul63 => 63u32,
            crate::pac::rcc::vals::Plln::Mul64 => 64u32,
            crate::pac::rcc::vals::Plln::Mul65 => 65u32,
            crate::pac::rcc::vals::Plln::Mul66 => 66u32,
            crate::pac::rcc::vals::Plln::Mul67 => 67u32,
            crate::pac::rcc::vals::Plln::Mul68 => 68u32,
            crate::pac::rcc::vals::Plln::Mul69 => 69u32,
            crate::pac::rcc::vals::Plln::Mul70 => 70u32,
            crate::pac::rcc::vals::Plln::Mul71 => 71u32,
            crate::pac::rcc::vals::Plln::Mul72 => 72u32,
            crate::pac::rcc::vals::Plln::Mul73 => 73u32,
            crate::pac::rcc::vals::Plln::Mul74 => 74u32,
            crate::pac::rcc::vals::Plln::Mul75 => 75u32,
            crate::pac::rcc::vals::Plln::Mul76 => 76u32,
            crate::pac::rcc::vals::Plln::Mul77 => 77u32,
            crate::pac::rcc::vals::Plln::Mul78 => 78u32,
            crate::pac::rcc::vals::Plln::Mul79 => 79u32,
            crate::pac::rcc::vals::Plln::Mul80 => 80u32,
            crate::pac::rcc::vals::Plln::Mul81 => 81u32,
            crate::pac::rcc::vals::Plln::Mul82 => 82u32,
            crate::pac::rcc::vals::Plln::Mul83 => 83u32,
            crate::pac::rcc::vals::Plln::Mul84 => 84u32,
            crate::pac::rcc::vals::Plln::Mul85 => 85u32,
            crate::pac::rcc::vals::Plln::Mul86 => 86u32,
            crate::pac::rcc::vals::Plln::Mul87 => 87u32,
            crate::pac::rcc::vals::Plln::Mul88 => 88u32,
            crate::pac::rcc::vals::Plln::Mul89 => 89u32,
            crate::pac::rcc::vals::Plln::Mul90 => 90u32,
            crate::pac::rcc::vals::Plln::Mul91 => 91u32,
            crate::pac::rcc::vals::Plln::Mul92 => 92u32,
            crate::pac::rcc::vals::Plln::Mul93 => 93u32,
            crate::pac::rcc::vals::Plln::Mul94 => 94u32,
            crate::pac::rcc::vals::Plln::Mul95 => 95u32,
            crate::pac::rcc::vals::Plln::Mul96 => 96u32,
            crate::pac::rcc::vals::Plln::Mul97 => 97u32,
            crate::pac::rcc::vals::Plln::Mul98 => 98u32,
            crate::pac::rcc::vals::Plln::Mul99 => 99u32,
            #[allow(unreachable_patterns)]
            _ => unreachable!(),
        }
    }
    fn denom(&self) -> u32 {
        match *self {
            crate::pac::rcc::vals::Plln::Mul100 => 1u32,
            crate::pac::rcc::vals::Plln::Mul101 => 1u32,
            crate::pac::rcc::vals::Plln::Mul102 => 1u32,
            crate::pac::rcc::vals::Plln::Mul103 => 1u32,
            crate::pac::rcc::vals::Plln::Mul104 => 1u32,
            crate::pac::rcc::vals::Plln::Mul105 => 1u32,
            crate::pac::rcc::vals::Plln::Mul106 => 1u32,
            crate::pac::rcc::vals::Plln::Mul107 => 1u32,
            crate::pac::rcc::vals::Plln::Mul108 => 1u32,
            crate::pac::rcc::vals::Plln::Mul109 => 1u32,
            crate::pac::rcc::vals::Plln::Mul110 => 1u32,
            crate::pac::rcc::vals::Plln::Mul111 => 1u32,
            crate::pac::rcc::vals::Plln::Mul112 => 1u32,
            crate::pac::rcc::vals::Plln::Mul113 => 1u32,
            crate::pac::rcc::vals::Plln::Mul114 => 1u32,
            crate::pac::rcc::vals::Plln::Mul115 => 1u32,
            crate::pac::rcc::vals::Plln::Mul116 => 1u32,
            crate::pac::rcc::vals::Plln::Mul117 => 1u32,
            crate::pac::rcc::vals::Plln::Mul118 => 1u32,
            crate::pac::rcc::vals::Plln::Mul119 => 1u32,
            crate::pac::rcc::vals::Plln::Mul120 => 1u32,
            crate::pac::rcc::vals::Plln::Mul121 => 1u32,
            crate::pac::rcc::vals::Plln::Mul122 => 1u32,
            crate::pac::rcc::vals::Plln::Mul123 => 1u32,
            crate::pac::rcc::vals::Plln::Mul124 => 1u32,
            crate::pac::rcc::vals::Plln::Mul125 => 1u32,
            crate::pac::rcc::vals::Plln::Mul126 => 1u32,
            crate::pac::rcc::vals::Plln::Mul127 => 1u32,
            crate::pac::rcc::vals::Plln::Mul128 => 1u32,
            crate::pac::rcc::vals::Plln::Mul129 => 1u32,
            crate::pac::rcc::vals::Plln::Mul130 => 1u32,
            crate::pac::rcc::vals::Plln::Mul131 => 1u32,
            crate::pac::rcc::vals::Plln::Mul132 => 1u32,
            crate::pac::rcc::vals::Plln::Mul133 => 1u32,
            crate::pac::rcc::vals::Plln::Mul134 => 1u32,
            crate::pac::rcc::vals::Plln::Mul135 => 1u32,
            crate::pac::rcc::vals::Plln::Mul136 => 1u32,
            crate::pac::rcc::vals::Plln::Mul137 => 1u32,
            crate::pac::rcc::vals::Plln::Mul138 => 1u32,
            crate::pac::rcc::vals::Plln::Mul139 => 1u32,
            crate::pac::rcc::vals::Plln::Mul140 => 1u32,
            crate::pac::rcc::vals::Plln::Mul141 => 1u32,
            crate::pac::rcc::vals::Plln::Mul142 => 1u32,
            crate::pac::rcc::vals::Plln::Mul143 => 1u32,
            crate::pac::rcc::vals::Plln::Mul144 => 1u32,
            crate::pac::rcc::vals::Plln::Mul145 => 1u32,
            crate::pac::rcc::vals::Plln::Mul146 => 1u32,
            crate::pac::rcc::vals::Plln::Mul147 => 1u32,
            crate::pac::rcc::vals::Plln::Mul148 => 1u32,
            crate::pac::rcc::vals::Plln::Mul149 => 1u32,
            crate::pac::rcc::vals::Plln::Mul150 => 1u32,
            crate::pac::rcc::vals::Plln::Mul151 => 1u32,
            crate::pac::rcc::vals::Plln::Mul152 => 1u32,
            crate::pac::rcc::vals::Plln::Mul153 => 1u32,
            crate::pac::rcc::vals::Plln::Mul154 => 1u32,
            crate::pac::rcc::vals::Plln::Mul155 => 1u32,
            crate::pac::rcc::vals::Plln::Mul156 => 1u32,
            crate::pac::rcc::vals::Plln::Mul157 => 1u32,
            crate::pac::rcc::vals::Plln::Mul158 => 1u32,
            crate::pac::rcc::vals::Plln::Mul159 => 1u32,
            crate::pac::rcc::vals::Plln::Mul160 => 1u32,
            crate::pac::rcc::vals::Plln::Mul161 => 1u32,
            crate::pac::rcc::vals::Plln::Mul162 => 1u32,
            crate::pac::rcc::vals::Plln::Mul163 => 1u32,
            crate::pac::rcc::vals::Plln::Mul164 => 1u32,
            crate::pac::rcc::vals::Plln::Mul165 => 1u32,
            crate::pac::rcc::vals::Plln::Mul166 => 1u32,
            crate::pac::rcc::vals::Plln::Mul167 => 1u32,
            crate::pac::rcc::vals::Plln::Mul168 => 1u32,
            crate::pac::rcc::vals::Plln::Mul169 => 1u32,
            crate::pac::rcc::vals::Plln::Mul170 => 1u32,
            crate::pac::rcc::vals::Plln::Mul171 => 1u32,
            crate::pac::rcc::vals::Plln::Mul172 => 1u32,
            crate::pac::rcc::vals::Plln::Mul173 => 1u32,
            crate::pac::rcc::vals::Plln::Mul174 => 1u32,
            crate::pac::rcc::vals::Plln::Mul175 => 1u32,
            crate::pac::rcc::vals::Plln::Mul176 => 1u32,
            crate::pac::rcc::vals::Plln::Mul177 => 1u32,
            crate::pac::rcc::vals::Plln::Mul178 => 1u32,
            crate::pac::rcc::vals::Plln::Mul179 => 1u32,
            crate::pac::rcc::vals::Plln::Mul180 => 1u32,
            crate::pac::rcc::vals::Plln::Mul181 => 1u32,
            crate::pac::rcc::vals::Plln::Mul182 => 1u32,
            crate::pac::rcc::vals::Plln::Mul183 => 1u32,
            crate::pac::rcc::vals::Plln::Mul184 => 1u32,
            crate::pac::rcc::vals::Plln::Mul185 => 1u32,
            crate::pac::rcc::vals::Plln::Mul186 => 1u32,
            crate::pac::rcc::vals::Plln::Mul187 => 1u32,
            crate::pac::rcc::vals::Plln::Mul188 => 1u32,
            crate::pac::rcc::vals::Plln::Mul189 => 1u32,
            crate::pac::rcc::vals::Plln::Mul190 => 1u32,
            crate::pac::rcc::vals::Plln::Mul191 => 1u32,
            crate::pac::rcc::vals::Plln::Mul192 => 1u32,
            crate::pac::rcc::vals::Plln::Mul193 => 1u32,
            crate::pac::rcc::vals::Plln::Mul194 => 1u32,
            crate::pac::rcc::vals::Plln::Mul195 => 1u32,
            crate::pac::rcc::vals::Plln::Mul196 => 1u32,
            crate::pac::rcc::vals::Plln::Mul197 => 1u32,
            crate::pac::rcc::vals::Plln::Mul198 => 1u32,
            crate::pac::rcc::vals::Plln::Mul199 => 1u32,
            crate::pac::rcc::vals::Plln::Mul200 => 1u32,
            crate::pac::rcc::vals::Plln::Mul201 => 1u32,
            crate::pac::rcc::vals::Plln::Mul202 => 1u32,
            crate::pac::rcc::vals::Plln::Mul203 => 1u32,
            crate::pac::rcc::vals::Plln::Mul204 => 1u32,
            crate::pac::rcc::vals::Plln::Mul205 => 1u32,
            crate::pac::rcc::vals::Plln::Mul206 => 1u32,
            crate::pac::rcc::vals::Plln::Mul207 => 1u32,
            crate::pac::rcc::vals::Plln::Mul208 => 1u32,
            crate::pac::rcc::vals::Plln::Mul209 => 1u32,
            crate::pac::rcc::vals::Plln::Mul210 => 1u32,
            crate::pac::rcc::vals::Plln::Mul211 => 1u32,
            crate::pac::rcc::vals::Plln::Mul212 => 1u32,
            crate::pac::rcc::vals::Plln::Mul213 => 1u32,
            crate::pac::rcc::vals::Plln::Mul214 => 1u32,
            crate::pac::rcc::vals::Plln::Mul215 => 1u32,
            crate::pac::rcc::vals::Plln::Mul216 => 1u32,
            crate::pac::rcc::vals::Plln::Mul217 => 1u32,
            crate::pac::rcc::vals::Plln::Mul218 => 1u32,
            crate::pac::rcc::vals::Plln::Mul219 => 1u32,
            crate::pac::rcc::vals::Plln::Mul220 => 1u32,
            crate::pac::rcc::vals::Plln::Mul221 => 1u32,
            crate::pac::rcc::vals::Plln::Mul222 => 1u32,
            crate::pac::rcc::vals::Plln::Mul223 => 1u32,
            crate::pac::rcc::vals::Plln::Mul224 => 1u32,
            crate::pac::rcc::vals::Plln::Mul225 => 1u32,
            crate::pac::rcc::vals::Plln::Mul226 => 1u32,
            crate::pac::rcc::vals::Plln::Mul227 => 1u32,
            crate::pac::rcc::vals::Plln::Mul228 => 1u32,
            crate::pac::rcc::vals::Plln::Mul229 => 1u32,
            crate::pac::rcc::vals::Plln::Mul230 => 1u32,
            crate::pac::rcc::vals::Plln::Mul231 => 1u32,
            crate::pac::rcc::vals::Plln::Mul232 => 1u32,
            crate::pac::rcc::vals::Plln::Mul233 => 1u32,
            crate::pac::rcc::vals::Plln::Mul234 => 1u32,
            crate::pac::rcc::vals::Plln::Mul235 => 1u32,
            crate::pac::rcc::vals::Plln::Mul236 => 1u32,
            crate::pac::rcc::vals::Plln::Mul237 => 1u32,
            crate::pac::rcc::vals::Plln::Mul238 => 1u32,
            crate::pac::rcc::vals::Plln::Mul239 => 1u32,
            crate::pac::rcc::vals::Plln::Mul240 => 1u32,
            crate::pac::rcc::vals::Plln::Mul241 => 1u32,
            crate::pac::rcc::vals::Plln::Mul242 => 1u32,
            crate::pac::rcc::vals::Plln::Mul243 => 1u32,
            crate::pac::rcc::vals::Plln::Mul244 => 1u32,
            crate::pac::rcc::vals::Plln::Mul245 => 1u32,
            crate::pac::rcc::vals::Plln::Mul246 => 1u32,
            crate::pac::rcc::vals::Plln::Mul247 => 1u32,
            crate::pac::rcc::vals::Plln::Mul248 => 1u32,
            crate::pac::rcc::vals::Plln::Mul249 => 1u32,
            crate::pac::rcc::vals::Plln::Mul250 => 1u32,
            crate::pac::rcc::vals::Plln::Mul251 => 1u32,
            crate::pac::rcc::vals::Plln::Mul252 => 1u32,
            crate::pac::rcc::vals::Plln::Mul253 => 1u32,
            crate::pac::rcc::vals::Plln::Mul254 => 1u32,
            crate::pac::rcc::vals::Plln::Mul255 => 1u32,
            crate::pac::rcc::vals::Plln::Mul256 => 1u32,
            crate::pac::rcc::vals::Plln::Mul257 => 1u32,
            crate::pac::rcc::vals::Plln::Mul258 => 1u32,
            crate::pac::rcc::vals::Plln::Mul259 => 1u32,
            crate::pac::rcc::vals::Plln::Mul260 => 1u32,
            crate::pac::rcc::vals::Plln::Mul261 => 1u32,
            crate::pac::rcc::vals::Plln::Mul262 => 1u32,
            crate::pac::rcc::vals::Plln::Mul263 => 1u32,
            crate::pac::rcc::vals::Plln::Mul264 => 1u32,
            crate::pac::rcc::vals::Plln::Mul265 => 1u32,
            crate::pac::rcc::vals::Plln::Mul266 => 1u32,
            crate::pac::rcc::vals::Plln::Mul267 => 1u32,
            crate::pac::rcc::vals::Plln::Mul268 => 1u32,
            crate::pac::rcc::vals::Plln::Mul269 => 1u32,
            crate::pac::rcc::vals::Plln::Mul270 => 1u32,
            crate::pac::rcc::vals::Plln::Mul271 => 1u32,
            crate::pac::rcc::vals::Plln::Mul272 => 1u32,
            crate::pac::rcc::vals::Plln::Mul273 => 1u32,
            crate::pac::rcc::vals::Plln::Mul274 => 1u32,
            crate::pac::rcc::vals::Plln::Mul275 => 1u32,
            crate::pac::rcc::vals::Plln::Mul276 => 1u32,
            crate::pac::rcc::vals::Plln::Mul277 => 1u32,
            crate::pac::rcc::vals::Plln::Mul278 => 1u32,
            crate::pac::rcc::vals::Plln::Mul279 => 1u32,
            crate::pac::rcc::vals::Plln::Mul280 => 1u32,
            crate::pac::rcc::vals::Plln::Mul281 => 1u32,
            crate::pac::rcc::vals::Plln::Mul282 => 1u32,
            crate::pac::rcc::vals::Plln::Mul283 => 1u32,
            crate::pac::rcc::vals::Plln::Mul284 => 1u32,
            crate::pac::rcc::vals::Plln::Mul285 => 1u32,
            crate::pac::rcc::vals::Plln::Mul286 => 1u32,
            crate::pac::rcc::vals::Plln::Mul287 => 1u32,
            crate::pac::rcc::vals::Plln::Mul288 => 1u32,
            crate::pac::rcc::vals::Plln::Mul289 => 1u32,
            crate::pac::rcc::vals::Plln::Mul290 => 1u32,
            crate::pac::rcc::vals::Plln::Mul291 => 1u32,
            crate::pac::rcc::vals::Plln::Mul292 => 1u32,
            crate::pac::rcc::vals::Plln::Mul293 => 1u32,
            crate::pac::rcc::vals::Plln::Mul294 => 1u32,
            crate::pac::rcc::vals::Plln::Mul295 => 1u32,
            crate::pac::rcc::vals::Plln::Mul296 => 1u32,
            crate::pac::rcc::vals::Plln::Mul297 => 1u32,
            crate::pac::rcc::vals::Plln::Mul298 => 1u32,
            crate::pac::rcc::vals::Plln::Mul299 => 1u32,
            crate::pac::rcc::vals::Plln::Mul300 => 1u32,
            crate::pac::rcc::vals::Plln::Mul301 => 1u32,
            crate::pac::rcc::vals::Plln::Mul302 => 1u32,
            crate::pac::rcc::vals::Plln::Mul303 => 1u32,
            crate::pac::rcc::vals::Plln::Mul304 => 1u32,
            crate::pac::rcc::vals::Plln::Mul305 => 1u32,
            crate::pac::rcc::vals::Plln::Mul306 => 1u32,
            crate::pac::rcc::vals::Plln::Mul307 => 1u32,
            crate::pac::rcc::vals::Plln::Mul308 => 1u32,
            crate::pac::rcc::vals::Plln::Mul309 => 1u32,
            crate::pac::rcc::vals::Plln::Mul310 => 1u32,
            crate::pac::rcc::vals::Plln::Mul311 => 1u32,
            crate::pac::rcc::vals::Plln::Mul312 => 1u32,
            crate::pac::rcc::vals::Plln::Mul313 => 1u32,
            crate::pac::rcc::vals::Plln::Mul314 => 1u32,
            crate::pac::rcc::vals::Plln::Mul315 => 1u32,
            crate::pac::rcc::vals::Plln::Mul316 => 1u32,
            crate::pac::rcc::vals::Plln::Mul317 => 1u32,
            crate::pac::rcc::vals::Plln::Mul318 => 1u32,
            crate::pac::rcc::vals::Plln::Mul319 => 1u32,
            crate::pac::rcc::vals::Plln::Mul320 => 1u32,
            crate::pac::rcc::vals::Plln::Mul321 => 1u32,
            crate::pac::rcc::vals::Plln::Mul322 => 1u32,
            crate::pac::rcc::vals::Plln::Mul323 => 1u32,
            crate::pac::rcc::vals::Plln::Mul324 => 1u32,
            crate::pac::rcc::vals::Plln::Mul325 => 1u32,
            crate::pac::rcc::vals::Plln::Mul326 => 1u32,
            crate::pac::rcc::vals::Plln::Mul327 => 1u32,
            crate::pac::rcc::vals::Plln::Mul328 => 1u32,
            crate::pac::rcc::vals::Plln::Mul329 => 1u32,
            crate::pac::rcc::vals::Plln::Mul330 => 1u32,
            crate::pac::rcc::vals::Plln::Mul331 => 1u32,
            crate::pac::rcc::vals::Plln::Mul332 => 1u32,
            crate::pac::rcc::vals::Plln::Mul333 => 1u32,
            crate::pac::rcc::vals::Plln::Mul334 => 1u32,
            crate::pac::rcc::vals::Plln::Mul335 => 1u32,
            crate::pac::rcc::vals::Plln::Mul336 => 1u32,
            crate::pac::rcc::vals::Plln::Mul337 => 1u32,
            crate::pac::rcc::vals::Plln::Mul338 => 1u32,
            crate::pac::rcc::vals::Plln::Mul339 => 1u32,
            crate::pac::rcc::vals::Plln::Mul340 => 1u32,
            crate::pac::rcc::vals::Plln::Mul341 => 1u32,
            crate::pac::rcc::vals::Plln::Mul342 => 1u32,
            crate::pac::rcc::vals::Plln::Mul343 => 1u32,
            crate::pac::rcc::vals::Plln::Mul344 => 1u32,
            crate::pac::rcc::vals::Plln::Mul345 => 1u32,
            crate::pac::rcc::vals::Plln::Mul346 => 1u32,
            crate::pac::rcc::vals::Plln::Mul347 => 1u32,
            crate::pac::rcc::vals::Plln::Mul348 => 1u32,
            crate::pac::rcc::vals::Plln::Mul349 => 1u32,
            crate::pac::rcc::vals::Plln::Mul350 => 1u32,
            crate::pac::rcc::vals::Plln::Mul351 => 1u32,
            crate::pac::rcc::vals::Plln::Mul352 => 1u32,
            crate::pac::rcc::vals::Plln::Mul353 => 1u32,
            crate::pac::rcc::vals::Plln::Mul354 => 1u32,
            crate::pac::rcc::vals::Plln::Mul355 => 1u32,
            crate::pac::rcc::vals::Plln::Mul356 => 1u32,
            crate::pac::rcc::vals::Plln::Mul357 => 1u32,
            crate::pac::rcc::vals::Plln::Mul358 => 1u32,
            crate::pac::rcc::vals::Plln::Mul359 => 1u32,
            crate::pac::rcc::vals::Plln::Mul360 => 1u32,
            crate::pac::rcc::vals::Plln::Mul361 => 1u32,
            crate::pac::rcc::vals::Plln::Mul362 => 1u32,
            crate::pac::rcc::vals::Plln::Mul363 => 1u32,
            crate::pac::rcc::vals::Plln::Mul364 => 1u32,
            crate::pac::rcc::vals::Plln::Mul365 => 1u32,
            crate::pac::rcc::vals::Plln::Mul366 => 1u32,
            crate::pac::rcc::vals::Plln::Mul367 => 1u32,
            crate::pac::rcc::vals::Plln::Mul368 => 1u32,
            crate::pac::rcc::vals::Plln::Mul369 => 1u32,
            crate::pac::rcc::vals::Plln::Mul370 => 1u32,
            crate::pac::rcc::vals::Plln::Mul371 => 1u32,
            crate::pac::rcc::vals::Plln::Mul372 => 1u32,
            crate::pac::rcc::vals::Plln::Mul373 => 1u32,
            crate::pac::rcc::vals::Plln::Mul374 => 1u32,
            crate::pac::rcc::vals::Plln::Mul375 => 1u32,
            crate::pac::rcc::vals::Plln::Mul376 => 1u32,
            crate::pac::rcc::vals::Plln::Mul377 => 1u32,
            crate::pac::rcc::vals::Plln::Mul378 => 1u32,
            crate::pac::rcc::vals::Plln::Mul379 => 1u32,
            crate::pac::rcc::vals::Plln::Mul380 => 1u32,
            crate::pac::rcc::vals::Plln::Mul381 => 1u32,
            crate::pac::rcc::vals::Plln::Mul382 => 1u32,
            crate::pac::rcc::vals::Plln::Mul383 => 1u32,
            crate::pac::rcc::vals::Plln::Mul384 => 1u32,
            crate::pac::rcc::vals::Plln::Mul385 => 1u32,
            crate::pac::rcc::vals::Plln::Mul386 => 1u32,
            crate::pac::rcc::vals::Plln::Mul387 => 1u32,
            crate::pac::rcc::vals::Plln::Mul388 => 1u32,
            crate::pac::rcc::vals::Plln::Mul389 => 1u32,
            crate::pac::rcc::vals::Plln::Mul390 => 1u32,
            crate::pac::rcc::vals::Plln::Mul391 => 1u32,
            crate::pac::rcc::vals::Plln::Mul392 => 1u32,
            crate::pac::rcc::vals::Plln::Mul393 => 1u32,
            crate::pac::rcc::vals::Plln::Mul394 => 1u32,
            crate::pac::rcc::vals::Plln::Mul395 => 1u32,
            crate::pac::rcc::vals::Plln::Mul396 => 1u32,
            crate::pac::rcc::vals::Plln::Mul397 => 1u32,
            crate::pac::rcc::vals::Plln::Mul398 => 1u32,
            crate::pac::rcc::vals::Plln::Mul399 => 1u32,
            crate::pac::rcc::vals::Plln::Mul400 => 1u32,
            crate::pac::rcc::vals::Plln::Mul401 => 1u32,
            crate::pac::rcc::vals::Plln::Mul402 => 1u32,
            crate::pac::rcc::vals::Plln::Mul403 => 1u32,
            crate::pac::rcc::vals::Plln::Mul404 => 1u32,
            crate::pac::rcc::vals::Plln::Mul405 => 1u32,
            crate::pac::rcc::vals::Plln::Mul406 => 1u32,
            crate::pac::rcc::vals::Plln::Mul407 => 1u32,
            crate::pac::rcc::vals::Plln::Mul408 => 1u32,
            crate::pac::rcc::vals::Plln::Mul409 => 1u32,
            crate::pac::rcc::vals::Plln::Mul410 => 1u32,
            crate::pac::rcc::vals::Plln::Mul411 => 1u32,
            crate::pac::rcc::vals::Plln::Mul412 => 1u32,
            crate::pac::rcc::vals::Plln::Mul413 => 1u32,
            crate::pac::rcc::vals::Plln::Mul414 => 1u32,
            crate::pac::rcc::vals::Plln::Mul415 => 1u32,
            crate::pac::rcc::vals::Plln::Mul416 => 1u32,
            crate::pac::rcc::vals::Plln::Mul417 => 1u32,
            crate::pac::rcc::vals::Plln::Mul418 => 1u32,
            crate::pac::rcc::vals::Plln::Mul419 => 1u32,
            crate::pac::rcc::vals::Plln::Mul420 => 1u32,
            crate::pac::rcc::vals::Plln::Mul421 => 1u32,
            crate::pac::rcc::vals::Plln::Mul422 => 1u32,
            crate::pac::rcc::vals::Plln::Mul423 => 1u32,
            crate::pac::rcc::vals::Plln::Mul424 => 1u32,
            crate::pac::rcc::vals::Plln::Mul425 => 1u32,
            crate::pac::rcc::vals::Plln::Mul426 => 1u32,
            crate::pac::rcc::vals::Plln::Mul427 => 1u32,
            crate::pac::rcc::vals::Plln::Mul428 => 1u32,
            crate::pac::rcc::vals::Plln::Mul429 => 1u32,
            crate::pac::rcc::vals::Plln::Mul430 => 1u32,
            crate::pac::rcc::vals::Plln::Mul431 => 1u32,
            crate::pac::rcc::vals::Plln::Mul432 => 1u32,
            crate::pac::rcc::vals::Plln::Mul50 => 1u32,
            crate::pac::rcc::vals::Plln::Mul51 => 1u32,
            crate::pac::rcc::vals::Plln::Mul52 => 1u32,
            crate::pac::rcc::vals::Plln::Mul53 => 1u32,
            crate::pac::rcc::vals::Plln::Mul54 => 1u32,
            crate::pac::rcc::vals::Plln::Mul55 => 1u32,
            crate::pac::rcc::vals::Plln::Mul56 => 1u32,
            crate::pac::rcc::vals::Plln::Mul57 => 1u32,
            crate::pac::rcc::vals::Plln::Mul58 => 1u32,
            crate::pac::rcc::vals::Plln::Mul59 => 1u32,
            crate::pac::rcc::vals::Plln::Mul60 => 1u32,
            crate::pac::rcc::vals::Plln::Mul61 => 1u32,
            crate::pac::rcc::vals::Plln::Mul62 => 1u32,
            crate::pac::rcc::vals::Plln::Mul63 => 1u32,
            crate::pac::rcc::vals::Plln::Mul64 => 1u32,
            crate::pac::rcc::vals::Plln::Mul65 => 1u32,
            crate::pac::rcc::vals::Plln::Mul66 => 1u32,
            crate::pac::rcc::vals::Plln::Mul67 => 1u32,
            crate::pac::rcc::vals::Plln::Mul68 => 1u32,
            crate::pac::rcc::vals::Plln::Mul69 => 1u32,
            crate::pac::rcc::vals::Plln::Mul70 => 1u32,
            crate::pac::rcc::vals::Plln::Mul71 => 1u32,
            crate::pac::rcc::vals::Plln::Mul72 => 1u32,
            crate::pac::rcc::vals::Plln::Mul73 => 1u32,
            crate::pac::rcc::vals::Plln::Mul74 => 1u32,
            crate::pac::rcc::vals::Plln::Mul75 => 1u32,
            crate::pac::rcc::vals::Plln::Mul76 => 1u32,
            crate::pac::rcc::vals::Plln::Mul77 => 1u32,
            crate::pac::rcc::vals::Plln::Mul78 => 1u32,
            crate::pac::rcc::vals::Plln::Mul79 => 1u32,
            crate::pac::rcc::vals::Plln::Mul80 => 1u32,
            crate::pac::rcc::vals::Plln::Mul81 => 1u32,
            crate::pac::rcc::vals::Plln::Mul82 => 1u32,
            crate::pac::rcc::vals::Plln::Mul83 => 1u32,
            crate::pac::rcc::vals::Plln::Mul84 => 1u32,
            crate::pac::rcc::vals::Plln::Mul85 => 1u32,
            crate::pac::rcc::vals::Plln::Mul86 => 1u32,
            crate::pac::rcc::vals::Plln::Mul87 => 1u32,
            crate::pac::rcc::vals::Plln::Mul88 => 1u32,
            crate::pac::rcc::vals::Plln::Mul89 => 1u32,
            crate::pac::rcc::vals::Plln::Mul90 => 1u32,
            crate::pac::rcc::vals::Plln::Mul91 => 1u32,
            crate::pac::rcc::vals::Plln::Mul92 => 1u32,
            crate::pac::rcc::vals::Plln::Mul93 => 1u32,
            crate::pac::rcc::vals::Plln::Mul94 => 1u32,
            crate::pac::rcc::vals::Plln::Mul95 => 1u32,
            crate::pac::rcc::vals::Plln::Mul96 => 1u32,
            crate::pac::rcc::vals::Plln::Mul97 => 1u32,
            crate::pac::rcc::vals::Plln::Mul98 => 1u32,
            crate::pac::rcc::vals::Plln::Mul99 => 1u32,
            #[allow(unreachable_patterns)]
            _ => unreachable!(),
        }
    }
}
impl crate::time::Prescaler for crate::pac::rcc::vals::Pllp {
    fn num(&self) -> u32 {
        match *self {
            crate::pac::rcc::vals::Pllp::Div2 => 2u32,
            crate::pac::rcc::vals::Pllp::Div4 => 4u32,
            crate::pac::rcc::vals::Pllp::Div6 => 6u32,
            crate::pac::rcc::vals::Pllp::Div8 => 8u32,
            #[allow(unreachable_patterns)]
            _ => unreachable!(),
        }
    }
    fn denom(&self) -> u32 {
        match *self {
            crate::pac::rcc::vals::Pllp::Div2 => 1u32,
            crate::pac::rcc::vals::Pllp::Div4 => 1u32,
            crate::pac::rcc::vals::Pllp::Div6 => 1u32,
            crate::pac::rcc::vals::Pllp::Div8 => 1u32,
            #[allow(unreachable_patterns)]
            _ => unreachable!(),
        }
    }
}
impl crate::time::Prescaler for crate::pac::rcc::vals::Pllq {
    fn num(&self) -> u32 {
        match *self {
            crate::pac::rcc::vals::Pllq::Div10 => 10u32,
            crate::pac::rcc::vals::Pllq::Div11 => 11u32,
            crate::pac::rcc::vals::Pllq::Div12 => 12u32,
            crate::pac::rcc::vals::Pllq::Div13 => 13u32,
            crate::pac::rcc::vals::Pllq::Div14 => 14u32,
            crate::pac::rcc::vals::Pllq::Div15 => 15u32,
            crate::pac::rcc::vals::Pllq::Div2 => 2u32,
            crate::pac::rcc::vals::Pllq::Div3 => 3u32,
            crate::pac::rcc::vals::Pllq::Div4 => 4u32,
            crate::pac::rcc::vals::Pllq::Div5 => 5u32,
            crate::pac::rcc::vals::Pllq::Div6 => 6u32,
            crate::pac::rcc::vals::Pllq::Div7 => 7u32,
            crate::pac::rcc::vals::Pllq::Div8 => 8u32,
            crate::pac::rcc::vals::Pllq::Div9 => 9u32,
            #[allow(unreachable_patterns)]
            _ => unreachable!(),
        }
    }
    fn denom(&self) -> u32 {
        match *self {
            crate::pac::rcc::vals::Pllq::Div10 => 1u32,
            crate::pac::rcc::vals::Pllq::Div11 => 1u32,
            crate::pac::rcc::vals::Pllq::Div12 => 1u32,
            crate::pac::rcc::vals::Pllq::Div13 => 1u32,
            crate::pac::rcc::vals::Pllq::Div14 => 1u32,
            crate::pac::rcc::vals::Pllq::Div15 => 1u32,
            crate::pac::rcc::vals::Pllq::Div2 => 1u32,
            crate::pac::rcc::vals::Pllq::Div3 => 1u32,
            crate::pac::rcc::vals::Pllq::Div4 => 1u32,
            crate::pac::rcc::vals::Pllq::Div5 => 1u32,
            crate::pac::rcc::vals::Pllq::Div6 => 1u32,
            crate::pac::rcc::vals::Pllq::Div7 => 1u32,
            crate::pac::rcc::vals::Pllq::Div8 => 1u32,
            crate::pac::rcc::vals::Pllq::Div9 => 1u32,
            #[allow(unreachable_patterns)]
            _ => unreachable!(),
        }
    }
}
impl crate::time::Prescaler for crate::pac::rcc::vals::Pllr {
    fn num(&self) -> u32 {
        match *self {
            crate::pac::rcc::vals::Pllr::Div2 => 2u32,
            crate::pac::rcc::vals::Pllr::Div3 => 3u32,
            crate::pac::rcc::vals::Pllr::Div4 => 4u32,
            crate::pac::rcc::vals::Pllr::Div5 => 5u32,
            crate::pac::rcc::vals::Pllr::Div6 => 6u32,
            crate::pac::rcc::vals::Pllr::Div7 => 7u32,
            #[allow(unreachable_patterns)]
            _ => unreachable!(),
        }
    }
    fn denom(&self) -> u32 {
        match *self {
            crate::pac::rcc::vals::Pllr::Div2 => 1u32,
            crate::pac::rcc::vals::Pllr::Div3 => 1u32,
            crate::pac::rcc::vals::Pllr::Div4 => 1u32,
            crate::pac::rcc::vals::Pllr::Div5 => 1u32,
            crate::pac::rcc::vals::Pllr::Div6 => 1u32,
            crate::pac::rcc::vals::Pllr::Div7 => 1u32,
            #[allow(unreachable_patterns)]
            _ => unreachable!(),
        }
    }
}
impl crate::time::Prescaler for crate::pac::rcc::vals::Ppre {
    fn num(&self) -> u32 {
        match *self {
            crate::pac::rcc::vals::Ppre::Div1 => 1u32,
            crate::pac::rcc::vals::Ppre::Div16 => 16u32,
            crate::pac::rcc::vals::Ppre::Div2 => 2u32,
            crate::pac::rcc::vals::Ppre::Div4 => 4u32,
            crate::pac::rcc::vals::Ppre::Div8 => 8u32,
            #[allow(unreachable_patterns)]
            _ => unreachable!(),
        }
    }
    fn denom(&self) -> u32 {
        match *self {
            crate::pac::rcc::vals::Ppre::Div1 => 1u32,
            crate::pac::rcc::vals::Ppre::Div16 => 1u32,
            crate::pac::rcc::vals::Ppre::Div2 => 1u32,
            crate::pac::rcc::vals::Ppre::Div4 => 1u32,
            crate::pac::rcc::vals::Ppre::Div8 => 1u32,
            #[allow(unreachable_patterns)]
            _ => unreachable!(),
        }
    }
}
impl crate::time::Prescaler for crate::pac::adccommon::vals::Adcpre {
    fn num(&self) -> u32 {
        match *self {
            crate::pac::adccommon::vals::Adcpre::Div2 => 2u32,
            crate::pac::adccommon::vals::Adcpre::Div4 => 4u32,
            crate::pac::adccommon::vals::Adcpre::Div6 => 6u32,
            crate::pac::adccommon::vals::Adcpre::Div8 => 8u32,
            #[allow(unreachable_patterns)]
            _ => unreachable!(),
        }
    }
    fn denom(&self) -> u32 {
        match *self {
            crate::pac::adccommon::vals::Adcpre::Div2 => 1u32,
            crate::pac::adccommon::vals::Adcpre::Div4 => 1u32,
            crate::pac::adccommon::vals::Adcpre::Div6 => 1u32,
            crate::pac::adccommon::vals::Adcpre::Div8 => 1u32,
            #[allow(unreachable_patterns)]
            _ => unreachable!(),
        }
    }
}
#[allow(non_camel_case_types)]
pub mod peripheral_interrupts {
    pub mod ADC1 {
        pub type GLOBAL = crate::interrupt::typelevel::ADC;
    }
    pub mod ADC1_COMMON {}
    pub mod CRC {}
    pub mod DBGMCU {}
    pub mod DMA1 {
        pub type CH0 = crate::interrupt::typelevel::DMA1_STREAM0;
        pub type CH1 = crate::interrupt::typelevel::DMA1_STREAM1;
        pub type CH2 = crate::interrupt::typelevel::DMA1_STREAM2;
        pub type CH3 = crate::interrupt::typelevel::DMA1_STREAM3;
        pub type CH4 = crate::interrupt::typelevel::DMA1_STREAM4;
        pub type CH5 = crate::interrupt::typelevel::DMA1_STREAM5;
        pub type CH6 = crate::interrupt::typelevel::DMA1_STREAM6;
        pub type CH7 = crate::interrupt::typelevel::DMA1_STREAM7;
    }
    pub mod DMA2 {
        pub type CH0 = crate::interrupt::typelevel::DMA2_STREAM0;
        pub type CH1 = crate::interrupt::typelevel::DMA2_STREAM1;
        pub type CH2 = crate::interrupt::typelevel::DMA2_STREAM2;
        pub type CH3 = crate::interrupt::typelevel::DMA2_STREAM3;
        pub type CH4 = crate::interrupt::typelevel::DMA2_STREAM4;
        pub type CH5 = crate::interrupt::typelevel::DMA2_STREAM5;
        pub type CH6 = crate::interrupt::typelevel::DMA2_STREAM6;
        pub type CH7 = crate::interrupt::typelevel::DMA2_STREAM7;
    }
    pub mod EXTI {
        pub type EXTI0 = crate::interrupt::typelevel::EXTI0;
        pub type EXTI1 = crate::interrupt::typelevel::EXTI1;
        pub type EXTI10 = crate::interrupt::typelevel::EXTI15_10;
        pub type EXTI11 = crate::interrupt::typelevel::EXTI15_10;
        pub type EXTI12 = crate::interrupt::typelevel::EXTI15_10;
        pub type EXTI13 = crate::interrupt::typelevel::EXTI15_10;
        pub type EXTI14 = crate::interrupt::typelevel::EXTI15_10;
        pub type EXTI15 = crate::interrupt::typelevel::EXTI15_10;
        pub type EXTI2 = crate::interrupt::typelevel::EXTI2;
        pub type EXTI3 = crate::interrupt::typelevel::EXTI3;
        pub type EXTI4 = crate::interrupt::typelevel::EXTI4;
        pub type EXTI5 = crate::interrupt::typelevel::EXTI9_5;
        pub type EXTI6 = crate::interrupt::typelevel::EXTI9_5;
        pub type EXTI7 = crate::interrupt::typelevel::EXTI9_5;
        pub type EXTI8 = crate::interrupt::typelevel::EXTI9_5;
        pub type EXTI9 = crate::interrupt::typelevel::EXTI9_5;
    }
    pub mod FLASH {
        pub type GLOBAL = crate::interrupt::typelevel::FLASH;
    }
    pub mod GPIOA {}
    pub mod GPIOB {}
    pub mod GPIOC {}
    pub mod GPIOD {}
    pub mod GPIOE {}
    pub mod GPIOH {}
    pub mod I2C1 {
        pub type ER = crate::interrupt::typelevel::I2C1_ER;
        pub type EV = crate::interrupt::typelevel::I2C1_EV;
    }
    pub mod I2C2 {
        pub type ER = crate::interrupt::typelevel::I2C2_ER;
        pub type EV = crate::interrupt::typelevel::I2C2_EV;
    }
    pub mod I2C3 {
        pub type ER = crate::interrupt::typelevel::I2C3_ER;
        pub type EV = crate::interrupt::typelevel::I2C3_EV;
    }
    pub mod I2S2 {
        pub type GLOBAL = crate::interrupt::typelevel::SPI2;
    }
    pub mod I2S3 {
        pub type GLOBAL = crate::interrupt::typelevel::SPI3;
    }
    pub mod IWDG {}
    pub mod PWR {}
    pub mod RCC {
        pub type GLOBAL = crate::interrupt::typelevel::RCC;
    }
    pub mod RTC {
        pub type ALARM = crate::interrupt::typelevel::RTC_ALARM;
        pub type STAMP = crate::interrupt::typelevel::TAMP_STAMP;
        pub type TAMP = crate::interrupt::typelevel::TAMP_STAMP;
        pub type WKUP = crate::interrupt::typelevel::RTC_WKUP;
    }
    pub mod SDIO {
        pub type GLOBAL = crate::interrupt::typelevel::SDIO;
    }
    pub mod SPI1 {
        pub type GLOBAL = crate::interrupt::typelevel::SPI1;
    }
    pub mod SPI2 {
        pub type GLOBAL = crate::interrupt::typelevel::SPI2;
    }
    pub mod SPI3 {
        pub type GLOBAL = crate::interrupt::typelevel::SPI3;
    }
    pub mod SYSCFG {}
    pub mod TIM1 {
        pub type BRK = crate::interrupt::typelevel::TIM1_BRK_TIM9;
        pub type CC = crate::interrupt::typelevel::TIM1_CC;
        pub type COM = crate::interrupt::typelevel::TIM1_TRG_COM_TIM11;
        pub type TRG = crate::interrupt::typelevel::TIM1_TRG_COM_TIM11;
        pub type UP = crate::interrupt::typelevel::TIM1_UP_TIM10;
    }
    pub mod TIM10 {
        pub type BRK = crate::interrupt::typelevel::TIM1_UP_TIM10;
        pub type CC = crate::interrupt::typelevel::TIM1_UP_TIM10;
        pub type COM = crate::interrupt::typelevel::TIM1_UP_TIM10;
        pub type DIR = crate::interrupt::typelevel::TIM1_UP_TIM10;
        pub type ER = crate::interrupt::typelevel::TIM1_UP_TIM10;
        pub type IDX = crate::interrupt::typelevel::TIM1_UP_TIM10;
        pub type TRG = crate::interrupt::typelevel::TIM1_UP_TIM10;
        pub type UP = crate::interrupt::typelevel::TIM1_UP_TIM10;
    }
    pub mod TIM11 {
        pub type BRK = crate::interrupt::typelevel::TIM1_TRG_COM_TIM11;
        pub type CC = crate::interrupt::typelevel::TIM1_TRG_COM_TIM11;
        pub type COM = crate::interrupt::typelevel::TIM1_TRG_COM_TIM11;
        pub type DIR = crate::interrupt::typelevel::TIM1_TRG_COM_TIM11;
        pub type ER = crate::interrupt::typelevel::TIM1_TRG_COM_TIM11;
        pub type IDX = crate::interrupt::typelevel::TIM1_TRG_COM_TIM11;
        pub type TRG = crate::interrupt::typelevel::TIM1_TRG_COM_TIM11;
        pub type UP = crate::interrupt::typelevel::TIM1_TRG_COM_TIM11;
    }
    pub mod TIM2 {
        pub type BRK = crate::interrupt::typelevel::TIM2;
        pub type CC = crate::interrupt::typelevel::TIM2;
        pub type COM = crate::interrupt::typelevel::TIM2;
        pub type DIR = crate::interrupt::typelevel::TIM2;
        pub type ER = crate::interrupt::typelevel::TIM2;
        pub type IDX = crate::interrupt::typelevel::TIM2;
        pub type TRG = crate::interrupt::typelevel::TIM2;
        pub type UP = crate::interrupt::typelevel::TIM2;
    }
    pub mod TIM3 {
        pub type BRK = crate::interrupt::typelevel::TIM3;
        pub type CC = crate::interrupt::typelevel::TIM3;
        pub type COM = crate::interrupt::typelevel::TIM3;
        pub type DIR = crate::interrupt::typelevel::TIM3;
        pub type ER = crate::interrupt::typelevel::TIM3;
        pub type IDX = crate::interrupt::typelevel::TIM3;
        pub type TRG = crate::interrupt::typelevel::TIM3;
        pub type UP = crate::interrupt::typelevel::TIM3;
    }
    pub mod TIM4 {
        pub type BRK = crate::interrupt::typelevel::TIM4;
        pub type CC = crate::interrupt::typelevel::TIM4;
        pub type COM = crate::interrupt::typelevel::TIM4;
        pub type DIR = crate::interrupt::typelevel::TIM4;
        pub type ER = crate::interrupt::typelevel::TIM4;
        pub type IDX = crate::interrupt::typelevel::TIM4;
        pub type TRG = crate::interrupt::typelevel::TIM4;
        pub type UP = crate::interrupt::typelevel::TIM4;
    }
    pub mod TIM5 {
        pub type BRK = crate::interrupt::typelevel::TIM5;
        pub type CC = crate::interrupt::typelevel::TIM5;
        pub type COM = crate::interrupt::typelevel::TIM5;
        pub type DIR = crate::interrupt::typelevel::TIM5;
        pub type ER = crate::interrupt::typelevel::TIM5;
        pub type IDX = crate::interrupt::typelevel::TIM5;
        pub type TRG = crate::interrupt::typelevel::TIM5;
        pub type UP = crate::interrupt::typelevel::TIM5;
    }
    pub mod TIM9 {
        pub type BRK = crate::interrupt::typelevel::TIM1_BRK_TIM9;
        pub type CC = crate::interrupt::typelevel::TIM1_BRK_TIM9;
        pub type COM = crate::interrupt::typelevel::TIM1_BRK_TIM9;
        pub type DIR = crate::interrupt::typelevel::TIM1_BRK_TIM9;
        pub type ER = crate::interrupt::typelevel::TIM1_BRK_TIM9;
        pub type IDX = crate::interrupt::typelevel::TIM1_BRK_TIM9;
        pub type TRG = crate::interrupt::typelevel::TIM1_BRK_TIM9;
        pub type UP = crate::interrupt::typelevel::TIM1_BRK_TIM9;
    }
    pub mod TS_CAL1 {}
    pub mod TS_CAL2 {}
    pub mod UID {}
    pub mod USART1 {
        pub type GLOBAL = crate::interrupt::typelevel::USART1;
    }
    pub mod USART2 {
        pub type GLOBAL = crate::interrupt::typelevel::USART2;
    }
    pub mod USART6 {
        pub type GLOBAL = crate::interrupt::typelevel::USART6;
    }
    pub mod USB_OTG_FS {
        pub type EP1_IN = crate::interrupt::typelevel::OTG_FS;
        pub type EP1_OUT = crate::interrupt::typelevel::OTG_FS;
        pub type GLOBAL = crate::interrupt::typelevel::OTG_FS;
        pub type WKUP = crate::interrupt::typelevel::OTG_FS_WKUP;
    }
    pub mod WWDG {
        pub type GLOBAL = crate::interrupt::typelevel::WWDG;
        pub type RST = crate::interrupt::typelevel::WWDG;
    }
}
#[cfg(dfsdm)]
pub mod dfsdm {
    #[doc = r" One [`crate::dfsdm::TransceiverBuilder`] per transceiver, one"]
    #[doc = r" [`crate::dfsdm::FilterBuilder`] per filter, and the shared"]
    #[doc = r" [`crate::dfsdm::DetectorsBuilder`]."]
    pub struct DfsdmSplit2Ch1Flt<T, C, S0, S1>
    where
        T: crate::dfsdm::Instance + crate::dfsdm::Flt1Ready,
        C: crate::dfsdm::ClockOutputMode,
        S0: crate::dfsdm::PinSet,
        S1: crate::dfsdm::PinSet,
    {
        #[doc = r" Builds the instance-level [`crate::dfsdm::ShortCircuitDetector`] and"]
        #[doc = r" [`crate::dfsdm::ClockAbsenceDetector`]."]
        pub detectors: crate::dfsdm::DetectorsBuilder<T>,
        #[doc = "Builder for [`crate::dfsdm::Transceiver`] 0."]
        pub ch0: crate::dfsdm::TransceiverBuilder<T, crate::dfsdm::Tcv0, C, S0, S1>,
        #[doc = "Builder for [`crate::dfsdm::Transceiver`] 1."]
        pub ch1: crate::dfsdm::TransceiverBuilder<T, crate::dfsdm::Tcv1, C, S1, S0>,
        #[doc = "Builder for [`crate::dfsdm::Filter`] 0."]
        pub flt0: crate::dfsdm::FilterBuilder<T, crate::dfsdm::Flt0>,
    }
    impl<T, C, S0, S1> crate::dfsdm::Tcv2SplitBuild<T, C, S0, S1> for crate::dfsdm::capability::Flt1
    where
        T: crate::dfsdm::Instance<
                Transceivers = crate::dfsdm::capability::Tcv2,
                Filters = crate::dfsdm::capability::Flt1,
            > + crate::dfsdm::Flt1Ready,
        C: crate::dfsdm::ClockOutputMode,
        S0: crate::dfsdm::PinSet,
        S1: crate::dfsdm::PinSet,
    {
        type Out = DfsdmSplit2Ch1Flt<T, C, S0, S1>;
        fn build<'d>(
            common: &mut crate::dfsdm::DfsdmCommon<'d, T, crate::dfsdm::Enabled>,
            ch0: (S0::Datin<'d>, S0::Ckin<'d>),
            ch1: (S1::Datin<'d>, S1::Ckin<'d>),
        ) -> Self::Out {
            common.insert_pin(0, crate::dfsdm::PinKind::Datin, S0::extract_datin(ch0.0));
            common.insert_pin(0, crate::dfsdm::PinKind::Ckin, S0::extract_ckin(ch0.1));
            common.insert_pin(1, crate::dfsdm::PinKind::Datin, S1::extract_datin(ch1.0));
            common.insert_pin(1, crate::dfsdm::PinKind::Ckin, S1::extract_ckin(ch1.1));
            DfsdmSplit2Ch1Flt {
                detectors: crate::dfsdm::DetectorsBuilder::new(),
                ch0: crate::dfsdm::TransceiverBuilder::new(),
                ch1: crate::dfsdm::TransceiverBuilder::new(),
                flt0: crate::dfsdm::FilterBuilder::new(),
            }
        }
    }
    #[doc = r" One [`crate::dfsdm::TransceiverBuilder`] per transceiver, one"]
    #[doc = r" [`crate::dfsdm::FilterBuilder`] per filter, and the shared"]
    #[doc = r" [`crate::dfsdm::DetectorsBuilder`]."]
    pub struct DfsdmSplit4Ch2Flt<T, C, S0, S1, S2, S3>
    where
        T: crate::dfsdm::Instance + crate::dfsdm::Flt2Ready,
        C: crate::dfsdm::ClockOutputMode,
        S0: crate::dfsdm::PinSet,
        S1: crate::dfsdm::PinSet,
        S2: crate::dfsdm::PinSet,
        S3: crate::dfsdm::PinSet,
    {
        #[doc = r" Builds the instance-level [`crate::dfsdm::ShortCircuitDetector`] and"]
        #[doc = r" [`crate::dfsdm::ClockAbsenceDetector`]."]
        pub detectors: crate::dfsdm::DetectorsBuilder<T>,
        #[doc = "Builder for [`crate::dfsdm::Transceiver`] 0."]
        pub ch0: crate::dfsdm::TransceiverBuilder<T, crate::dfsdm::Tcv0, C, S0, S1>,
        #[doc = "Builder for [`crate::dfsdm::Transceiver`] 1."]
        pub ch1: crate::dfsdm::TransceiverBuilder<T, crate::dfsdm::Tcv1, C, S1, S2>,
        #[doc = "Builder for [`crate::dfsdm::Transceiver`] 2."]
        pub ch2: crate::dfsdm::TransceiverBuilder<T, crate::dfsdm::Tcv2, C, S2, S3>,
        #[doc = "Builder for [`crate::dfsdm::Transceiver`] 3."]
        pub ch3: crate::dfsdm::TransceiverBuilder<T, crate::dfsdm::Tcv3, C, S3, S0>,
        #[doc = "Builder for [`crate::dfsdm::Filter`] 0."]
        pub flt0: crate::dfsdm::FilterBuilder<T, crate::dfsdm::Flt0>,
        #[doc = "Builder for [`crate::dfsdm::Filter`] 1."]
        pub flt1: crate::dfsdm::FilterBuilder<T, crate::dfsdm::Flt1>,
    }
    impl<T, C, S0, S1, S2, S3> crate::dfsdm::Tcv4SplitBuild<T, C, S0, S1, S2, S3>
        for crate::dfsdm::capability::Flt2
    where
        T: crate::dfsdm::Instance<
                Transceivers = crate::dfsdm::capability::Tcv4,
                Filters = crate::dfsdm::capability::Flt2,
            > + crate::dfsdm::Flt2Ready,
        C: crate::dfsdm::ClockOutputMode,
        S0: crate::dfsdm::PinSet,
        S1: crate::dfsdm::PinSet,
        S2: crate::dfsdm::PinSet,
        S3: crate::dfsdm::PinSet,
    {
        type Out = DfsdmSplit4Ch2Flt<T, C, S0, S1, S2, S3>;
        fn build<'d>(
            common: &mut crate::dfsdm::DfsdmCommon<'d, T, crate::dfsdm::Enabled>,
            ch0: (S0::Datin<'d>, S0::Ckin<'d>),
            ch1: (S1::Datin<'d>, S1::Ckin<'d>),
            ch2: (S2::Datin<'d>, S2::Ckin<'d>),
            ch3: (S3::Datin<'d>, S3::Ckin<'d>),
        ) -> Self::Out {
            common.insert_pin(0, crate::dfsdm::PinKind::Datin, S0::extract_datin(ch0.0));
            common.insert_pin(0, crate::dfsdm::PinKind::Ckin, S0::extract_ckin(ch0.1));
            common.insert_pin(1, crate::dfsdm::PinKind::Datin, S1::extract_datin(ch1.0));
            common.insert_pin(1, crate::dfsdm::PinKind::Ckin, S1::extract_ckin(ch1.1));
            common.insert_pin(2, crate::dfsdm::PinKind::Datin, S2::extract_datin(ch2.0));
            common.insert_pin(2, crate::dfsdm::PinKind::Ckin, S2::extract_ckin(ch2.1));
            common.insert_pin(3, crate::dfsdm::PinKind::Datin, S3::extract_datin(ch3.0));
            common.insert_pin(3, crate::dfsdm::PinKind::Ckin, S3::extract_ckin(ch3.1));
            DfsdmSplit4Ch2Flt {
                detectors: crate::dfsdm::DetectorsBuilder::new(),
                ch0: crate::dfsdm::TransceiverBuilder::new(),
                ch1: crate::dfsdm::TransceiverBuilder::new(),
                ch2: crate::dfsdm::TransceiverBuilder::new(),
                ch3: crate::dfsdm::TransceiverBuilder::new(),
                flt0: crate::dfsdm::FilterBuilder::new(),
                flt1: crate::dfsdm::FilterBuilder::new(),
            }
        }
    }
    #[doc = r" One [`crate::dfsdm::TransceiverBuilder`] per transceiver, one"]
    #[doc = r" [`crate::dfsdm::FilterBuilder`] per filter, and the shared"]
    #[doc = r" [`crate::dfsdm::DetectorsBuilder`]."]
    pub struct DfsdmSplit4Ch4Flt<T, C, S0, S1, S2, S3>
    where
        T: crate::dfsdm::Instance + crate::dfsdm::Flt4Ready,
        C: crate::dfsdm::ClockOutputMode,
        S0: crate::dfsdm::PinSet,
        S1: crate::dfsdm::PinSet,
        S2: crate::dfsdm::PinSet,
        S3: crate::dfsdm::PinSet,
    {
        #[doc = r" Builds the instance-level [`crate::dfsdm::ShortCircuitDetector`] and"]
        #[doc = r" [`crate::dfsdm::ClockAbsenceDetector`]."]
        pub detectors: crate::dfsdm::DetectorsBuilder<T>,
        #[doc = "Builder for [`crate::dfsdm::Transceiver`] 0."]
        pub ch0: crate::dfsdm::TransceiverBuilder<T, crate::dfsdm::Tcv0, C, S0, S1>,
        #[doc = "Builder for [`crate::dfsdm::Transceiver`] 1."]
        pub ch1: crate::dfsdm::TransceiverBuilder<T, crate::dfsdm::Tcv1, C, S1, S2>,
        #[doc = "Builder for [`crate::dfsdm::Transceiver`] 2."]
        pub ch2: crate::dfsdm::TransceiverBuilder<T, crate::dfsdm::Tcv2, C, S2, S3>,
        #[doc = "Builder for [`crate::dfsdm::Transceiver`] 3."]
        pub ch3: crate::dfsdm::TransceiverBuilder<T, crate::dfsdm::Tcv3, C, S3, S0>,
        #[doc = "Builder for [`crate::dfsdm::Filter`] 0."]
        pub flt0: crate::dfsdm::FilterBuilder<T, crate::dfsdm::Flt0>,
        #[doc = "Builder for [`crate::dfsdm::Filter`] 1."]
        pub flt1: crate::dfsdm::FilterBuilder<T, crate::dfsdm::Flt1>,
        #[doc = "Builder for [`crate::dfsdm::Filter`] 2."]
        pub flt2: crate::dfsdm::FilterBuilder<T, crate::dfsdm::Flt2>,
        #[doc = "Builder for [`crate::dfsdm::Filter`] 3."]
        pub flt3: crate::dfsdm::FilterBuilder<T, crate::dfsdm::Flt3>,
    }
    impl<T, C, S0, S1, S2, S3> crate::dfsdm::Tcv4SplitBuild<T, C, S0, S1, S2, S3>
        for crate::dfsdm::capability::Flt4
    where
        T: crate::dfsdm::Instance<
                Transceivers = crate::dfsdm::capability::Tcv4,
                Filters = crate::dfsdm::capability::Flt4,
            > + crate::dfsdm::Flt4Ready,
        C: crate::dfsdm::ClockOutputMode,
        S0: crate::dfsdm::PinSet,
        S1: crate::dfsdm::PinSet,
        S2: crate::dfsdm::PinSet,
        S3: crate::dfsdm::PinSet,
    {
        type Out = DfsdmSplit4Ch4Flt<T, C, S0, S1, S2, S3>;
        fn build<'d>(
            common: &mut crate::dfsdm::DfsdmCommon<'d, T, crate::dfsdm::Enabled>,
            ch0: (S0::Datin<'d>, S0::Ckin<'d>),
            ch1: (S1::Datin<'d>, S1::Ckin<'d>),
            ch2: (S2::Datin<'d>, S2::Ckin<'d>),
            ch3: (S3::Datin<'d>, S3::Ckin<'d>),
        ) -> Self::Out {
            common.insert_pin(0, crate::dfsdm::PinKind::Datin, S0::extract_datin(ch0.0));
            common.insert_pin(0, crate::dfsdm::PinKind::Ckin, S0::extract_ckin(ch0.1));
            common.insert_pin(1, crate::dfsdm::PinKind::Datin, S1::extract_datin(ch1.0));
            common.insert_pin(1, crate::dfsdm::PinKind::Ckin, S1::extract_ckin(ch1.1));
            common.insert_pin(2, crate::dfsdm::PinKind::Datin, S2::extract_datin(ch2.0));
            common.insert_pin(2, crate::dfsdm::PinKind::Ckin, S2::extract_ckin(ch2.1));
            common.insert_pin(3, crate::dfsdm::PinKind::Datin, S3::extract_datin(ch3.0));
            common.insert_pin(3, crate::dfsdm::PinKind::Ckin, S3::extract_ckin(ch3.1));
            DfsdmSplit4Ch4Flt {
                detectors: crate::dfsdm::DetectorsBuilder::new(),
                ch0: crate::dfsdm::TransceiverBuilder::new(),
                ch1: crate::dfsdm::TransceiverBuilder::new(),
                ch2: crate::dfsdm::TransceiverBuilder::new(),
                ch3: crate::dfsdm::TransceiverBuilder::new(),
                flt0: crate::dfsdm::FilterBuilder::new(),
                flt1: crate::dfsdm::FilterBuilder::new(),
                flt2: crate::dfsdm::FilterBuilder::new(),
                flt3: crate::dfsdm::FilterBuilder::new(),
            }
        }
    }
    #[doc = r" One [`crate::dfsdm::TransceiverBuilder`] per transceiver, one"]
    #[doc = r" [`crate::dfsdm::FilterBuilder`] per filter, and the shared"]
    #[doc = r" [`crate::dfsdm::DetectorsBuilder`]."]
    pub struct DfsdmSplit8Ch4Flt<T, C, S0, S1, S2, S3, S4, S5, S6, S7>
    where
        T: crate::dfsdm::Instance + crate::dfsdm::Flt4Ready,
        C: crate::dfsdm::ClockOutputMode,
        S0: crate::dfsdm::PinSet,
        S1: crate::dfsdm::PinSet,
        S2: crate::dfsdm::PinSet,
        S3: crate::dfsdm::PinSet,
        S4: crate::dfsdm::PinSet,
        S5: crate::dfsdm::PinSet,
        S6: crate::dfsdm::PinSet,
        S7: crate::dfsdm::PinSet,
    {
        #[doc = r" Builds the instance-level [`crate::dfsdm::ShortCircuitDetector`] and"]
        #[doc = r" [`crate::dfsdm::ClockAbsenceDetector`]."]
        pub detectors: crate::dfsdm::DetectorsBuilder<T>,
        #[doc = "Builder for [`crate::dfsdm::Transceiver`] 0."]
        pub ch0: crate::dfsdm::TransceiverBuilder<T, crate::dfsdm::Tcv0, C, S0, S1>,
        #[doc = "Builder for [`crate::dfsdm::Transceiver`] 1."]
        pub ch1: crate::dfsdm::TransceiverBuilder<T, crate::dfsdm::Tcv1, C, S1, S2>,
        #[doc = "Builder for [`crate::dfsdm::Transceiver`] 2."]
        pub ch2: crate::dfsdm::TransceiverBuilder<T, crate::dfsdm::Tcv2, C, S2, S3>,
        #[doc = "Builder for [`crate::dfsdm::Transceiver`] 3."]
        pub ch3: crate::dfsdm::TransceiverBuilder<T, crate::dfsdm::Tcv3, C, S3, S4>,
        #[doc = "Builder for [`crate::dfsdm::Transceiver`] 4."]
        pub ch4: crate::dfsdm::TransceiverBuilder<T, crate::dfsdm::Tcv4, C, S4, S5>,
        #[doc = "Builder for [`crate::dfsdm::Transceiver`] 5."]
        pub ch5: crate::dfsdm::TransceiverBuilder<T, crate::dfsdm::Tcv5, C, S5, S6>,
        #[doc = "Builder for [`crate::dfsdm::Transceiver`] 6."]
        pub ch6: crate::dfsdm::TransceiverBuilder<T, crate::dfsdm::Tcv6, C, S6, S7>,
        #[doc = "Builder for [`crate::dfsdm::Transceiver`] 7."]
        pub ch7: crate::dfsdm::TransceiverBuilder<T, crate::dfsdm::Tcv7, C, S7, S0>,
        #[doc = "Builder for [`crate::dfsdm::Filter`] 0."]
        pub flt0: crate::dfsdm::FilterBuilder<T, crate::dfsdm::Flt0>,
        #[doc = "Builder for [`crate::dfsdm::Filter`] 1."]
        pub flt1: crate::dfsdm::FilterBuilder<T, crate::dfsdm::Flt1>,
        #[doc = "Builder for [`crate::dfsdm::Filter`] 2."]
        pub flt2: crate::dfsdm::FilterBuilder<T, crate::dfsdm::Flt2>,
        #[doc = "Builder for [`crate::dfsdm::Filter`] 3."]
        pub flt3: crate::dfsdm::FilterBuilder<T, crate::dfsdm::Flt3>,
    }
    impl<T, C, S0, S1, S2, S3, S4, S5, S6, S7>
        crate::dfsdm::Tcv8SplitBuild<T, C, S0, S1, S2, S3, S4, S5, S6, S7>
        for crate::dfsdm::capability::Flt4
    where
        T: crate::dfsdm::Instance<
                Transceivers = crate::dfsdm::capability::Tcv8,
                Filters = crate::dfsdm::capability::Flt4,
            > + crate::dfsdm::Flt4Ready,
        C: crate::dfsdm::ClockOutputMode,
        S0: crate::dfsdm::PinSet,
        S1: crate::dfsdm::PinSet,
        S2: crate::dfsdm::PinSet,
        S3: crate::dfsdm::PinSet,
        S4: crate::dfsdm::PinSet,
        S5: crate::dfsdm::PinSet,
        S6: crate::dfsdm::PinSet,
        S7: crate::dfsdm::PinSet,
    {
        type Out = DfsdmSplit8Ch4Flt<T, C, S0, S1, S2, S3, S4, S5, S6, S7>;
        fn build<'d>(
            common: &mut crate::dfsdm::DfsdmCommon<'d, T, crate::dfsdm::Enabled>,
            ch0: (S0::Datin<'d>, S0::Ckin<'d>),
            ch1: (S1::Datin<'d>, S1::Ckin<'d>),
            ch2: (S2::Datin<'d>, S2::Ckin<'d>),
            ch3: (S3::Datin<'d>, S3::Ckin<'d>),
            ch4: (S4::Datin<'d>, S4::Ckin<'d>),
            ch5: (S5::Datin<'d>, S5::Ckin<'d>),
            ch6: (S6::Datin<'d>, S6::Ckin<'d>),
            ch7: (S7::Datin<'d>, S7::Ckin<'d>),
        ) -> Self::Out {
            common.insert_pin(0, crate::dfsdm::PinKind::Datin, S0::extract_datin(ch0.0));
            common.insert_pin(0, crate::dfsdm::PinKind::Ckin, S0::extract_ckin(ch0.1));
            common.insert_pin(1, crate::dfsdm::PinKind::Datin, S1::extract_datin(ch1.0));
            common.insert_pin(1, crate::dfsdm::PinKind::Ckin, S1::extract_ckin(ch1.1));
            common.insert_pin(2, crate::dfsdm::PinKind::Datin, S2::extract_datin(ch2.0));
            common.insert_pin(2, crate::dfsdm::PinKind::Ckin, S2::extract_ckin(ch2.1));
            common.insert_pin(3, crate::dfsdm::PinKind::Datin, S3::extract_datin(ch3.0));
            common.insert_pin(3, crate::dfsdm::PinKind::Ckin, S3::extract_ckin(ch3.1));
            common.insert_pin(4, crate::dfsdm::PinKind::Datin, S4::extract_datin(ch4.0));
            common.insert_pin(4, crate::dfsdm::PinKind::Ckin, S4::extract_ckin(ch4.1));
            common.insert_pin(5, crate::dfsdm::PinKind::Datin, S5::extract_datin(ch5.0));
            common.insert_pin(5, crate::dfsdm::PinKind::Ckin, S5::extract_ckin(ch5.1));
            common.insert_pin(6, crate::dfsdm::PinKind::Datin, S6::extract_datin(ch6.0));
            common.insert_pin(6, crate::dfsdm::PinKind::Ckin, S6::extract_ckin(ch6.1));
            common.insert_pin(7, crate::dfsdm::PinKind::Datin, S7::extract_datin(ch7.0));
            common.insert_pin(7, crate::dfsdm::PinKind::Ckin, S7::extract_ckin(ch7.1));
            DfsdmSplit8Ch4Flt {
                detectors: crate::dfsdm::DetectorsBuilder::new(),
                ch0: crate::dfsdm::TransceiverBuilder::new(),
                ch1: crate::dfsdm::TransceiverBuilder::new(),
                ch2: crate::dfsdm::TransceiverBuilder::new(),
                ch3: crate::dfsdm::TransceiverBuilder::new(),
                ch4: crate::dfsdm::TransceiverBuilder::new(),
                ch5: crate::dfsdm::TransceiverBuilder::new(),
                ch6: crate::dfsdm::TransceiverBuilder::new(),
                ch7: crate::dfsdm::TransceiverBuilder::new(),
                flt0: crate::dfsdm::FilterBuilder::new(),
                flt1: crate::dfsdm::FilterBuilder::new(),
                flt2: crate::dfsdm::FilterBuilder::new(),
                flt3: crate::dfsdm::FilterBuilder::new(),
            }
        }
    }
    #[doc = r" One [`crate::dfsdm::TransceiverBuilder`] per transceiver, one"]
    #[doc = r" [`crate::dfsdm::FilterBuilder`] per filter, and the shared"]
    #[doc = r" [`crate::dfsdm::DetectorsBuilder`]."]
    pub struct DfsdmSplit8Ch6Flt<T, C, S0, S1, S2, S3, S4, S5, S6, S7>
    where
        T: crate::dfsdm::Instance + crate::dfsdm::Flt6Ready,
        C: crate::dfsdm::ClockOutputMode,
        S0: crate::dfsdm::PinSet,
        S1: crate::dfsdm::PinSet,
        S2: crate::dfsdm::PinSet,
        S3: crate::dfsdm::PinSet,
        S4: crate::dfsdm::PinSet,
        S5: crate::dfsdm::PinSet,
        S6: crate::dfsdm::PinSet,
        S7: crate::dfsdm::PinSet,
    {
        #[doc = r" Builds the instance-level [`crate::dfsdm::ShortCircuitDetector`] and"]
        #[doc = r" [`crate::dfsdm::ClockAbsenceDetector`]."]
        pub detectors: crate::dfsdm::DetectorsBuilder<T>,
        #[doc = "Builder for [`crate::dfsdm::Transceiver`] 0."]
        pub ch0: crate::dfsdm::TransceiverBuilder<T, crate::dfsdm::Tcv0, C, S0, S1>,
        #[doc = "Builder for [`crate::dfsdm::Transceiver`] 1."]
        pub ch1: crate::dfsdm::TransceiverBuilder<T, crate::dfsdm::Tcv1, C, S1, S2>,
        #[doc = "Builder for [`crate::dfsdm::Transceiver`] 2."]
        pub ch2: crate::dfsdm::TransceiverBuilder<T, crate::dfsdm::Tcv2, C, S2, S3>,
        #[doc = "Builder for [`crate::dfsdm::Transceiver`] 3."]
        pub ch3: crate::dfsdm::TransceiverBuilder<T, crate::dfsdm::Tcv3, C, S3, S4>,
        #[doc = "Builder for [`crate::dfsdm::Transceiver`] 4."]
        pub ch4: crate::dfsdm::TransceiverBuilder<T, crate::dfsdm::Tcv4, C, S4, S5>,
        #[doc = "Builder for [`crate::dfsdm::Transceiver`] 5."]
        pub ch5: crate::dfsdm::TransceiverBuilder<T, crate::dfsdm::Tcv5, C, S5, S6>,
        #[doc = "Builder for [`crate::dfsdm::Transceiver`] 6."]
        pub ch6: crate::dfsdm::TransceiverBuilder<T, crate::dfsdm::Tcv6, C, S6, S7>,
        #[doc = "Builder for [`crate::dfsdm::Transceiver`] 7."]
        pub ch7: crate::dfsdm::TransceiverBuilder<T, crate::dfsdm::Tcv7, C, S7, S0>,
        #[doc = "Builder for [`crate::dfsdm::Filter`] 0."]
        pub flt0: crate::dfsdm::FilterBuilder<T, crate::dfsdm::Flt0>,
        #[doc = "Builder for [`crate::dfsdm::Filter`] 1."]
        pub flt1: crate::dfsdm::FilterBuilder<T, crate::dfsdm::Flt1>,
        #[doc = "Builder for [`crate::dfsdm::Filter`] 2."]
        pub flt2: crate::dfsdm::FilterBuilder<T, crate::dfsdm::Flt2>,
        #[doc = "Builder for [`crate::dfsdm::Filter`] 3."]
        pub flt3: crate::dfsdm::FilterBuilder<T, crate::dfsdm::Flt3>,
        #[doc = "Builder for [`crate::dfsdm::Filter`] 4."]
        pub flt4: crate::dfsdm::FilterBuilder<T, crate::dfsdm::Flt4>,
        #[doc = "Builder for [`crate::dfsdm::Filter`] 5."]
        pub flt5: crate::dfsdm::FilterBuilder<T, crate::dfsdm::Flt5>,
    }
    impl<T, C, S0, S1, S2, S3, S4, S5, S6, S7>
        crate::dfsdm::Tcv8SplitBuild<T, C, S0, S1, S2, S3, S4, S5, S6, S7>
        for crate::dfsdm::capability::Flt6
    where
        T: crate::dfsdm::Instance<
                Transceivers = crate::dfsdm::capability::Tcv8,
                Filters = crate::dfsdm::capability::Flt6,
            > + crate::dfsdm::Flt6Ready,
        C: crate::dfsdm::ClockOutputMode,
        S0: crate::dfsdm::PinSet,
        S1: crate::dfsdm::PinSet,
        S2: crate::dfsdm::PinSet,
        S3: crate::dfsdm::PinSet,
        S4: crate::dfsdm::PinSet,
        S5: crate::dfsdm::PinSet,
        S6: crate::dfsdm::PinSet,
        S7: crate::dfsdm::PinSet,
    {
        type Out = DfsdmSplit8Ch6Flt<T, C, S0, S1, S2, S3, S4, S5, S6, S7>;
        fn build<'d>(
            common: &mut crate::dfsdm::DfsdmCommon<'d, T, crate::dfsdm::Enabled>,
            ch0: (S0::Datin<'d>, S0::Ckin<'d>),
            ch1: (S1::Datin<'d>, S1::Ckin<'d>),
            ch2: (S2::Datin<'d>, S2::Ckin<'d>),
            ch3: (S3::Datin<'d>, S3::Ckin<'d>),
            ch4: (S4::Datin<'d>, S4::Ckin<'d>),
            ch5: (S5::Datin<'d>, S5::Ckin<'d>),
            ch6: (S6::Datin<'d>, S6::Ckin<'d>),
            ch7: (S7::Datin<'d>, S7::Ckin<'d>),
        ) -> Self::Out {
            common.insert_pin(0, crate::dfsdm::PinKind::Datin, S0::extract_datin(ch0.0));
            common.insert_pin(0, crate::dfsdm::PinKind::Ckin, S0::extract_ckin(ch0.1));
            common.insert_pin(1, crate::dfsdm::PinKind::Datin, S1::extract_datin(ch1.0));
            common.insert_pin(1, crate::dfsdm::PinKind::Ckin, S1::extract_ckin(ch1.1));
            common.insert_pin(2, crate::dfsdm::PinKind::Datin, S2::extract_datin(ch2.0));
            common.insert_pin(2, crate::dfsdm::PinKind::Ckin, S2::extract_ckin(ch2.1));
            common.insert_pin(3, crate::dfsdm::PinKind::Datin, S3::extract_datin(ch3.0));
            common.insert_pin(3, crate::dfsdm::PinKind::Ckin, S3::extract_ckin(ch3.1));
            common.insert_pin(4, crate::dfsdm::PinKind::Datin, S4::extract_datin(ch4.0));
            common.insert_pin(4, crate::dfsdm::PinKind::Ckin, S4::extract_ckin(ch4.1));
            common.insert_pin(5, crate::dfsdm::PinKind::Datin, S5::extract_datin(ch5.0));
            common.insert_pin(5, crate::dfsdm::PinKind::Ckin, S5::extract_ckin(ch5.1));
            common.insert_pin(6, crate::dfsdm::PinKind::Datin, S6::extract_datin(ch6.0));
            common.insert_pin(6, crate::dfsdm::PinKind::Ckin, S6::extract_ckin(ch6.1));
            common.insert_pin(7, crate::dfsdm::PinKind::Datin, S7::extract_datin(ch7.0));
            common.insert_pin(7, crate::dfsdm::PinKind::Ckin, S7::extract_ckin(ch7.1));
            DfsdmSplit8Ch6Flt {
                detectors: crate::dfsdm::DetectorsBuilder::new(),
                ch0: crate::dfsdm::TransceiverBuilder::new(),
                ch1: crate::dfsdm::TransceiverBuilder::new(),
                ch2: crate::dfsdm::TransceiverBuilder::new(),
                ch3: crate::dfsdm::TransceiverBuilder::new(),
                ch4: crate::dfsdm::TransceiverBuilder::new(),
                ch5: crate::dfsdm::TransceiverBuilder::new(),
                ch6: crate::dfsdm::TransceiverBuilder::new(),
                ch7: crate::dfsdm::TransceiverBuilder::new(),
                flt0: crate::dfsdm::FilterBuilder::new(),
                flt1: crate::dfsdm::FilterBuilder::new(),
                flt2: crate::dfsdm::FilterBuilder::new(),
                flt3: crate::dfsdm::FilterBuilder::new(),
                flt4: crate::dfsdm::FilterBuilder::new(),
                flt5: crate::dfsdm::FilterBuilder::new(),
            }
        }
    }
    #[doc = r" One [`crate::dfsdm::TransceiverBuilder`] per transceiver, one"]
    #[doc = r" [`crate::dfsdm::FilterBuilder`] per filter, and the shared"]
    #[doc = r" [`crate::dfsdm::DetectorsBuilder`]."]
    pub struct DfsdmSplit8Ch8Flt<T, C, S0, S1, S2, S3, S4, S5, S6, S7>
    where
        T: crate::dfsdm::Instance + crate::dfsdm::Flt8Ready,
        C: crate::dfsdm::ClockOutputMode,
        S0: crate::dfsdm::PinSet,
        S1: crate::dfsdm::PinSet,
        S2: crate::dfsdm::PinSet,
        S3: crate::dfsdm::PinSet,
        S4: crate::dfsdm::PinSet,
        S5: crate::dfsdm::PinSet,
        S6: crate::dfsdm::PinSet,
        S7: crate::dfsdm::PinSet,
    {
        #[doc = r" Builds the instance-level [`crate::dfsdm::ShortCircuitDetector`] and"]
        #[doc = r" [`crate::dfsdm::ClockAbsenceDetector`]."]
        pub detectors: crate::dfsdm::DetectorsBuilder<T>,
        #[doc = "Builder for [`crate::dfsdm::Transceiver`] 0."]
        pub ch0: crate::dfsdm::TransceiverBuilder<T, crate::dfsdm::Tcv0, C, S0, S1>,
        #[doc = "Builder for [`crate::dfsdm::Transceiver`] 1."]
        pub ch1: crate::dfsdm::TransceiverBuilder<T, crate::dfsdm::Tcv1, C, S1, S2>,
        #[doc = "Builder for [`crate::dfsdm::Transceiver`] 2."]
        pub ch2: crate::dfsdm::TransceiverBuilder<T, crate::dfsdm::Tcv2, C, S2, S3>,
        #[doc = "Builder for [`crate::dfsdm::Transceiver`] 3."]
        pub ch3: crate::dfsdm::TransceiverBuilder<T, crate::dfsdm::Tcv3, C, S3, S4>,
        #[doc = "Builder for [`crate::dfsdm::Transceiver`] 4."]
        pub ch4: crate::dfsdm::TransceiverBuilder<T, crate::dfsdm::Tcv4, C, S4, S5>,
        #[doc = "Builder for [`crate::dfsdm::Transceiver`] 5."]
        pub ch5: crate::dfsdm::TransceiverBuilder<T, crate::dfsdm::Tcv5, C, S5, S6>,
        #[doc = "Builder for [`crate::dfsdm::Transceiver`] 6."]
        pub ch6: crate::dfsdm::TransceiverBuilder<T, crate::dfsdm::Tcv6, C, S6, S7>,
        #[doc = "Builder for [`crate::dfsdm::Transceiver`] 7."]
        pub ch7: crate::dfsdm::TransceiverBuilder<T, crate::dfsdm::Tcv7, C, S7, S0>,
        #[doc = "Builder for [`crate::dfsdm::Filter`] 0."]
        pub flt0: crate::dfsdm::FilterBuilder<T, crate::dfsdm::Flt0>,
        #[doc = "Builder for [`crate::dfsdm::Filter`] 1."]
        pub flt1: crate::dfsdm::FilterBuilder<T, crate::dfsdm::Flt1>,
        #[doc = "Builder for [`crate::dfsdm::Filter`] 2."]
        pub flt2: crate::dfsdm::FilterBuilder<T, crate::dfsdm::Flt2>,
        #[doc = "Builder for [`crate::dfsdm::Filter`] 3."]
        pub flt3: crate::dfsdm::FilterBuilder<T, crate::dfsdm::Flt3>,
        #[doc = "Builder for [`crate::dfsdm::Filter`] 4."]
        pub flt4: crate::dfsdm::FilterBuilder<T, crate::dfsdm::Flt4>,
        #[doc = "Builder for [`crate::dfsdm::Filter`] 5."]
        pub flt5: crate::dfsdm::FilterBuilder<T, crate::dfsdm::Flt5>,
        #[doc = "Builder for [`crate::dfsdm::Filter`] 6."]
        pub flt6: crate::dfsdm::FilterBuilder<T, crate::dfsdm::Flt6>,
        #[doc = "Builder for [`crate::dfsdm::Filter`] 7."]
        pub flt7: crate::dfsdm::FilterBuilder<T, crate::dfsdm::Flt7>,
    }
    impl<T, C, S0, S1, S2, S3, S4, S5, S6, S7>
        crate::dfsdm::Tcv8SplitBuild<T, C, S0, S1, S2, S3, S4, S5, S6, S7>
        for crate::dfsdm::capability::Flt8
    where
        T: crate::dfsdm::Instance<
                Transceivers = crate::dfsdm::capability::Tcv8,
                Filters = crate::dfsdm::capability::Flt8,
            > + crate::dfsdm::Flt8Ready,
        C: crate::dfsdm::ClockOutputMode,
        S0: crate::dfsdm::PinSet,
        S1: crate::dfsdm::PinSet,
        S2: crate::dfsdm::PinSet,
        S3: crate::dfsdm::PinSet,
        S4: crate::dfsdm::PinSet,
        S5: crate::dfsdm::PinSet,
        S6: crate::dfsdm::PinSet,
        S7: crate::dfsdm::PinSet,
    {
        type Out = DfsdmSplit8Ch8Flt<T, C, S0, S1, S2, S3, S4, S5, S6, S7>;
        fn build<'d>(
            common: &mut crate::dfsdm::DfsdmCommon<'d, T, crate::dfsdm::Enabled>,
            ch0: (S0::Datin<'d>, S0::Ckin<'d>),
            ch1: (S1::Datin<'d>, S1::Ckin<'d>),
            ch2: (S2::Datin<'d>, S2::Ckin<'d>),
            ch3: (S3::Datin<'d>, S3::Ckin<'d>),
            ch4: (S4::Datin<'d>, S4::Ckin<'d>),
            ch5: (S5::Datin<'d>, S5::Ckin<'d>),
            ch6: (S6::Datin<'d>, S6::Ckin<'d>),
            ch7: (S7::Datin<'d>, S7::Ckin<'d>),
        ) -> Self::Out {
            common.insert_pin(0, crate::dfsdm::PinKind::Datin, S0::extract_datin(ch0.0));
            common.insert_pin(0, crate::dfsdm::PinKind::Ckin, S0::extract_ckin(ch0.1));
            common.insert_pin(1, crate::dfsdm::PinKind::Datin, S1::extract_datin(ch1.0));
            common.insert_pin(1, crate::dfsdm::PinKind::Ckin, S1::extract_ckin(ch1.1));
            common.insert_pin(2, crate::dfsdm::PinKind::Datin, S2::extract_datin(ch2.0));
            common.insert_pin(2, crate::dfsdm::PinKind::Ckin, S2::extract_ckin(ch2.1));
            common.insert_pin(3, crate::dfsdm::PinKind::Datin, S3::extract_datin(ch3.0));
            common.insert_pin(3, crate::dfsdm::PinKind::Ckin, S3::extract_ckin(ch3.1));
            common.insert_pin(4, crate::dfsdm::PinKind::Datin, S4::extract_datin(ch4.0));
            common.insert_pin(4, crate::dfsdm::PinKind::Ckin, S4::extract_ckin(ch4.1));
            common.insert_pin(5, crate::dfsdm::PinKind::Datin, S5::extract_datin(ch5.0));
            common.insert_pin(5, crate::dfsdm::PinKind::Ckin, S5::extract_ckin(ch5.1));
            common.insert_pin(6, crate::dfsdm::PinKind::Datin, S6::extract_datin(ch6.0));
            common.insert_pin(6, crate::dfsdm::PinKind::Ckin, S6::extract_ckin(ch6.1));
            common.insert_pin(7, crate::dfsdm::PinKind::Datin, S7::extract_datin(ch7.0));
            common.insert_pin(7, crate::dfsdm::PinKind::Ckin, S7::extract_ckin(ch7.1));
            DfsdmSplit8Ch8Flt {
                detectors: crate::dfsdm::DetectorsBuilder::new(),
                ch0: crate::dfsdm::TransceiverBuilder::new(),
                ch1: crate::dfsdm::TransceiverBuilder::new(),
                ch2: crate::dfsdm::TransceiverBuilder::new(),
                ch3: crate::dfsdm::TransceiverBuilder::new(),
                ch4: crate::dfsdm::TransceiverBuilder::new(),
                ch5: crate::dfsdm::TransceiverBuilder::new(),
                ch6: crate::dfsdm::TransceiverBuilder::new(),
                ch7: crate::dfsdm::TransceiverBuilder::new(),
                flt0: crate::dfsdm::FilterBuilder::new(),
                flt1: crate::dfsdm::FilterBuilder::new(),
                flt2: crate::dfsdm::FilterBuilder::new(),
                flt3: crate::dfsdm::FilterBuilder::new(),
                flt4: crate::dfsdm::FilterBuilder::new(),
                flt5: crate::dfsdm::FilterBuilder::new(),
                flt6: crate::dfsdm::FilterBuilder::new(),
                flt7: crate::dfsdm::FilterBuilder::new(),
            }
        }
    }
    #[doc = r" The pin selectors handed to the [`crate::dfsdm::Dfsdm::configure_pins`]"]
    #[doc = r" closure. Declare each transceiver's pins with [`crate::dfsdm::Sel::datin`],"]
    #[doc = r" [`crate::dfsdm::Sel::datin_ckin`] or [`crate::dfsdm::Sel::none`]."]
    pub struct ChannelSelectors2<T: crate::dfsdm::Instance> {
        #[doc = "Pin selector for transceiver 0."]
        pub ch0: crate::dfsdm::Sel<T, crate::dfsdm::Tcv0>,
        #[doc = "Pin selector for transceiver 1."]
        pub ch1: crate::dfsdm::Sel<T, crate::dfsdm::Tcv1>,
    }
    impl<T: crate::dfsdm::Instance> ChannelSelectors2<T> {
        pub(crate) fn new() -> Self {
            Self {
                ch0: crate::dfsdm::Sel::new(),
                ch1: crate::dfsdm::Sel::new(),
            }
        }
    }
    impl crate::dfsdm::Shape for crate::dfsdm::capability::Tcv2 {
        type Selectors<T: crate::dfsdm::Instance> = ChannelSelectors2<T>;
        fn selectors<T: crate::dfsdm::Instance>() -> Self::Selectors<T> {
            ChannelSelectors2::new()
        }
    }
    #[doc = r" The pin selectors handed to the [`crate::dfsdm::Dfsdm::configure_pins`]"]
    #[doc = r" closure. Declare each transceiver's pins with [`crate::dfsdm::Sel::datin`],"]
    #[doc = r" [`crate::dfsdm::Sel::datin_ckin`] or [`crate::dfsdm::Sel::none`]."]
    pub struct ChannelSelectors4<T: crate::dfsdm::Instance> {
        #[doc = "Pin selector for transceiver 0."]
        pub ch0: crate::dfsdm::Sel<T, crate::dfsdm::Tcv0>,
        #[doc = "Pin selector for transceiver 1."]
        pub ch1: crate::dfsdm::Sel<T, crate::dfsdm::Tcv1>,
        #[doc = "Pin selector for transceiver 2."]
        pub ch2: crate::dfsdm::Sel<T, crate::dfsdm::Tcv2>,
        #[doc = "Pin selector for transceiver 3."]
        pub ch3: crate::dfsdm::Sel<T, crate::dfsdm::Tcv3>,
    }
    impl<T: crate::dfsdm::Instance> ChannelSelectors4<T> {
        pub(crate) fn new() -> Self {
            Self {
                ch0: crate::dfsdm::Sel::new(),
                ch1: crate::dfsdm::Sel::new(),
                ch2: crate::dfsdm::Sel::new(),
                ch3: crate::dfsdm::Sel::new(),
            }
        }
    }
    impl crate::dfsdm::Shape for crate::dfsdm::capability::Tcv4 {
        type Selectors<T: crate::dfsdm::Instance> = ChannelSelectors4<T>;
        fn selectors<T: crate::dfsdm::Instance>() -> Self::Selectors<T> {
            ChannelSelectors4::new()
        }
    }
    #[doc = r" The pin selectors handed to the [`crate::dfsdm::Dfsdm::configure_pins`]"]
    #[doc = r" closure. Declare each transceiver's pins with [`crate::dfsdm::Sel::datin`],"]
    #[doc = r" [`crate::dfsdm::Sel::datin_ckin`] or [`crate::dfsdm::Sel::none`]."]
    pub struct ChannelSelectors8<T: crate::dfsdm::Instance> {
        #[doc = "Pin selector for transceiver 0."]
        pub ch0: crate::dfsdm::Sel<T, crate::dfsdm::Tcv0>,
        #[doc = "Pin selector for transceiver 1."]
        pub ch1: crate::dfsdm::Sel<T, crate::dfsdm::Tcv1>,
        #[doc = "Pin selector for transceiver 2."]
        pub ch2: crate::dfsdm::Sel<T, crate::dfsdm::Tcv2>,
        #[doc = "Pin selector for transceiver 3."]
        pub ch3: crate::dfsdm::Sel<T, crate::dfsdm::Tcv3>,
        #[doc = "Pin selector for transceiver 4."]
        pub ch4: crate::dfsdm::Sel<T, crate::dfsdm::Tcv4>,
        #[doc = "Pin selector for transceiver 5."]
        pub ch5: crate::dfsdm::Sel<T, crate::dfsdm::Tcv5>,
        #[doc = "Pin selector for transceiver 6."]
        pub ch6: crate::dfsdm::Sel<T, crate::dfsdm::Tcv6>,
        #[doc = "Pin selector for transceiver 7."]
        pub ch7: crate::dfsdm::Sel<T, crate::dfsdm::Tcv7>,
    }
    impl<T: crate::dfsdm::Instance> ChannelSelectors8<T> {
        pub(crate) fn new() -> Self {
            Self {
                ch0: crate::dfsdm::Sel::new(),
                ch1: crate::dfsdm::Sel::new(),
                ch2: crate::dfsdm::Sel::new(),
                ch3: crate::dfsdm::Sel::new(),
                ch4: crate::dfsdm::Sel::new(),
                ch5: crate::dfsdm::Sel::new(),
                ch6: crate::dfsdm::Sel::new(),
                ch7: crate::dfsdm::Sel::new(),
            }
        }
    }
    impl crate::dfsdm::Shape for crate::dfsdm::capability::Tcv8 {
        type Selectors<T: crate::dfsdm::Instance> = ChannelSelectors8<T>;
        fn selectors<T: crate::dfsdm::Instance>() -> Self::Selectors<T> {
            ChannelSelectors8::new()
        }
    }
    impl<'d, T, C, C0, C1> crate::dfsdm::ChannelCfgTuple<'d, T, C> for (C0, C1)
    where
        T: crate::dfsdm::Instance<Transceivers = crate::dfsdm::capability::Tcv2>,
        C: crate::dfsdm::ClockOutputMode,
        C0: crate::dfsdm::ChannelCfg<'d, T, crate::dfsdm::Tcv0>,
        C1: crate::dfsdm::ChannelCfg<'d, T, crate::dfsdm::Tcv1>,
        T::Filters: crate::dfsdm::Tcv2SplitBuild<
            T,
            C,
            <C0 as crate::dfsdm::ChannelCfg<'d, T, crate::dfsdm::Tcv0>>::Presence,
            <C1 as crate::dfsdm::ChannelCfg<'d, T, crate::dfsdm::Tcv1>>::Presence,
        >,
    {
        type Split = <T::Filters as crate::dfsdm::Tcv2SplitBuild<
            T,
            C,
            <C0 as crate::dfsdm::ChannelCfg<'d, T, crate::dfsdm::Tcv0>>::Presence,
            <C1 as crate::dfsdm::ChannelCfg<'d, T, crate::dfsdm::Tcv1>>::Presence,
        >>::Out;
        fn split_parts(
            self,
            common: &mut crate::dfsdm::DfsdmCommon<'d, T, crate::dfsdm::Enabled>,
        ) -> Self::Split {
            let (d0, k0) = self.0.into_parts();
            let (d1, k1) = self.1.into_parts();
            <T::Filters as crate::dfsdm::Tcv2SplitBuild<
                T,
                C,
                <C0 as crate::dfsdm::ChannelCfg<'d, T, crate::dfsdm::Tcv0>>::Presence,
                <C1 as crate::dfsdm::ChannelCfg<'d, T, crate::dfsdm::Tcv1>>::Presence,
            >>::build(common, (d0, k0), (d1, k1))
        }
    }
    impl<'d, T, C, C0, C1, C2, C3> crate::dfsdm::ChannelCfgTuple<'d, T, C> for (C0, C1, C2, C3)
    where
        T: crate::dfsdm::Instance<Transceivers = crate::dfsdm::capability::Tcv4>,
        C: crate::dfsdm::ClockOutputMode,
        C0: crate::dfsdm::ChannelCfg<'d, T, crate::dfsdm::Tcv0>,
        C1: crate::dfsdm::ChannelCfg<'d, T, crate::dfsdm::Tcv1>,
        C2: crate::dfsdm::ChannelCfg<'d, T, crate::dfsdm::Tcv2>,
        C3: crate::dfsdm::ChannelCfg<'d, T, crate::dfsdm::Tcv3>,
        T::Filters: crate::dfsdm::Tcv4SplitBuild<
            T,
            C,
            <C0 as crate::dfsdm::ChannelCfg<'d, T, crate::dfsdm::Tcv0>>::Presence,
            <C1 as crate::dfsdm::ChannelCfg<'d, T, crate::dfsdm::Tcv1>>::Presence,
            <C2 as crate::dfsdm::ChannelCfg<'d, T, crate::dfsdm::Tcv2>>::Presence,
            <C3 as crate::dfsdm::ChannelCfg<'d, T, crate::dfsdm::Tcv3>>::Presence,
        >,
    {
        type Split = <T::Filters as crate::dfsdm::Tcv4SplitBuild<
            T,
            C,
            <C0 as crate::dfsdm::ChannelCfg<'d, T, crate::dfsdm::Tcv0>>::Presence,
            <C1 as crate::dfsdm::ChannelCfg<'d, T, crate::dfsdm::Tcv1>>::Presence,
            <C2 as crate::dfsdm::ChannelCfg<'d, T, crate::dfsdm::Tcv2>>::Presence,
            <C3 as crate::dfsdm::ChannelCfg<'d, T, crate::dfsdm::Tcv3>>::Presence,
        >>::Out;
        fn split_parts(
            self,
            common: &mut crate::dfsdm::DfsdmCommon<'d, T, crate::dfsdm::Enabled>,
        ) -> Self::Split {
            let (d0, k0) = self.0.into_parts();
            let (d1, k1) = self.1.into_parts();
            let (d2, k2) = self.2.into_parts();
            let (d3, k3) = self.3.into_parts();
            <T::Filters as crate::dfsdm::Tcv4SplitBuild<
                T,
                C,
                <C0 as crate::dfsdm::ChannelCfg<'d, T, crate::dfsdm::Tcv0>>::Presence,
                <C1 as crate::dfsdm::ChannelCfg<'d, T, crate::dfsdm::Tcv1>>::Presence,
                <C2 as crate::dfsdm::ChannelCfg<'d, T, crate::dfsdm::Tcv2>>::Presence,
                <C3 as crate::dfsdm::ChannelCfg<'d, T, crate::dfsdm::Tcv3>>::Presence,
            >>::build(common, (d0, k0), (d1, k1), (d2, k2), (d3, k3))
        }
    }
    impl<'d, T, C, C0, C1, C2, C3, C4, C5, C6, C7> crate::dfsdm::ChannelCfgTuple<'d, T, C>
        for (C0, C1, C2, C3, C4, C5, C6, C7)
    where
        T: crate::dfsdm::Instance<Transceivers = crate::dfsdm::capability::Tcv8>,
        C: crate::dfsdm::ClockOutputMode,
        C0: crate::dfsdm::ChannelCfg<'d, T, crate::dfsdm::Tcv0>,
        C1: crate::dfsdm::ChannelCfg<'d, T, crate::dfsdm::Tcv1>,
        C2: crate::dfsdm::ChannelCfg<'d, T, crate::dfsdm::Tcv2>,
        C3: crate::dfsdm::ChannelCfg<'d, T, crate::dfsdm::Tcv3>,
        C4: crate::dfsdm::ChannelCfg<'d, T, crate::dfsdm::Tcv4>,
        C5: crate::dfsdm::ChannelCfg<'d, T, crate::dfsdm::Tcv5>,
        C6: crate::dfsdm::ChannelCfg<'d, T, crate::dfsdm::Tcv6>,
        C7: crate::dfsdm::ChannelCfg<'d, T, crate::dfsdm::Tcv7>,
        T::Filters: crate::dfsdm::Tcv8SplitBuild<
            T,
            C,
            <C0 as crate::dfsdm::ChannelCfg<'d, T, crate::dfsdm::Tcv0>>::Presence,
            <C1 as crate::dfsdm::ChannelCfg<'d, T, crate::dfsdm::Tcv1>>::Presence,
            <C2 as crate::dfsdm::ChannelCfg<'d, T, crate::dfsdm::Tcv2>>::Presence,
            <C3 as crate::dfsdm::ChannelCfg<'d, T, crate::dfsdm::Tcv3>>::Presence,
            <C4 as crate::dfsdm::ChannelCfg<'d, T, crate::dfsdm::Tcv4>>::Presence,
            <C5 as crate::dfsdm::ChannelCfg<'d, T, crate::dfsdm::Tcv5>>::Presence,
            <C6 as crate::dfsdm::ChannelCfg<'d, T, crate::dfsdm::Tcv6>>::Presence,
            <C7 as crate::dfsdm::ChannelCfg<'d, T, crate::dfsdm::Tcv7>>::Presence,
        >,
    {
        type Split = <T::Filters as crate::dfsdm::Tcv8SplitBuild<
            T,
            C,
            <C0 as crate::dfsdm::ChannelCfg<'d, T, crate::dfsdm::Tcv0>>::Presence,
            <C1 as crate::dfsdm::ChannelCfg<'d, T, crate::dfsdm::Tcv1>>::Presence,
            <C2 as crate::dfsdm::ChannelCfg<'d, T, crate::dfsdm::Tcv2>>::Presence,
            <C3 as crate::dfsdm::ChannelCfg<'d, T, crate::dfsdm::Tcv3>>::Presence,
            <C4 as crate::dfsdm::ChannelCfg<'d, T, crate::dfsdm::Tcv4>>::Presence,
            <C5 as crate::dfsdm::ChannelCfg<'d, T, crate::dfsdm::Tcv5>>::Presence,
            <C6 as crate::dfsdm::ChannelCfg<'d, T, crate::dfsdm::Tcv6>>::Presence,
            <C7 as crate::dfsdm::ChannelCfg<'d, T, crate::dfsdm::Tcv7>>::Presence,
        >>::Out;
        fn split_parts(
            self,
            common: &mut crate::dfsdm::DfsdmCommon<'d, T, crate::dfsdm::Enabled>,
        ) -> Self::Split {
            let (d0, k0) = self.0.into_parts();
            let (d1, k1) = self.1.into_parts();
            let (d2, k2) = self.2.into_parts();
            let (d3, k3) = self.3.into_parts();
            let (d4, k4) = self.4.into_parts();
            let (d5, k5) = self.5.into_parts();
            let (d6, k6) = self.6.into_parts();
            let (d7, k7) = self.7.into_parts();
            <T::Filters as crate::dfsdm::Tcv8SplitBuild<
                T,
                C,
                <C0 as crate::dfsdm::ChannelCfg<'d, T, crate::dfsdm::Tcv0>>::Presence,
                <C1 as crate::dfsdm::ChannelCfg<'d, T, crate::dfsdm::Tcv1>>::Presence,
                <C2 as crate::dfsdm::ChannelCfg<'d, T, crate::dfsdm::Tcv2>>::Presence,
                <C3 as crate::dfsdm::ChannelCfg<'d, T, crate::dfsdm::Tcv3>>::Presence,
                <C4 as crate::dfsdm::ChannelCfg<'d, T, crate::dfsdm::Tcv4>>::Presence,
                <C5 as crate::dfsdm::ChannelCfg<'d, T, crate::dfsdm::Tcv5>>::Presence,
                <C6 as crate::dfsdm::ChannelCfg<'d, T, crate::dfsdm::Tcv6>>::Presence,
                <C7 as crate::dfsdm::ChannelCfg<'d, T, crate::dfsdm::Tcv7>>::Presence,
            >>::build(
                common,
                (d0, k0),
                (d1, k1),
                (d2, k2),
                (d3, k3),
                (d4, k4),
                (d5, k5),
                (d6, k6),
                (d7, k7),
            )
        }
    }
}
dma_channel_impl!(DMA1_CH0, crate::interrupt::typelevel::DMA1_STREAM0);
dma_channel_impl!(DMA1_CH1, crate::interrupt::typelevel::DMA1_STREAM1);
dma_channel_impl!(DMA1_CH2, crate::interrupt::typelevel::DMA1_STREAM2);
dma_channel_impl!(DMA1_CH3, crate::interrupt::typelevel::DMA1_STREAM3);
dma_channel_impl!(DMA1_CH4, crate::interrupt::typelevel::DMA1_STREAM4);
dma_channel_impl!(DMA1_CH5, crate::interrupt::typelevel::DMA1_STREAM5);
dma_channel_impl!(DMA1_CH6, crate::interrupt::typelevel::DMA1_STREAM6);
dma_channel_impl!(DMA1_CH7, crate::interrupt::typelevel::DMA1_STREAM7);
dma_channel_impl!(DMA2_CH0, crate::interrupt::typelevel::DMA2_STREAM0);
dma_channel_impl!(DMA2_CH1, crate::interrupt::typelevel::DMA2_STREAM1);
dma_channel_impl!(DMA2_CH2, crate::interrupt::typelevel::DMA2_STREAM2);
dma_channel_impl!(DMA2_CH3, crate::interrupt::typelevel::DMA2_STREAM3);
dma_channel_impl!(DMA2_CH4, crate::interrupt::typelevel::DMA2_STREAM4);
dma_channel_impl!(DMA2_CH5, crate::interrupt::typelevel::DMA2_STREAM5);
dma_channel_impl!(DMA2_CH6, crate::interrupt::typelevel::DMA2_STREAM6);
dma_channel_impl!(DMA2_CH7, crate::interrupt::typelevel::DMA2_STREAM7);
pub(crate) const DMA_CHANNELS: &[crate::dma::ChannelInfo] = &[
    crate::dma::ChannelInfo {
        dma: crate::dma::DmaInfo::Dma(crate::pac::DMA1),
        num: 0usize,
        #[cfg(feature = "low-power")]
        stop_mode: crate::rcc::StopMode::Stop1,
    },
    crate::dma::ChannelInfo {
        dma: crate::dma::DmaInfo::Dma(crate::pac::DMA1),
        num: 1usize,
        #[cfg(feature = "low-power")]
        stop_mode: crate::rcc::StopMode::Stop1,
    },
    crate::dma::ChannelInfo {
        dma: crate::dma::DmaInfo::Dma(crate::pac::DMA1),
        num: 2usize,
        #[cfg(feature = "low-power")]
        stop_mode: crate::rcc::StopMode::Stop1,
    },
    crate::dma::ChannelInfo {
        dma: crate::dma::DmaInfo::Dma(crate::pac::DMA1),
        num: 3usize,
        #[cfg(feature = "low-power")]
        stop_mode: crate::rcc::StopMode::Stop1,
    },
    crate::dma::ChannelInfo {
        dma: crate::dma::DmaInfo::Dma(crate::pac::DMA1),
        num: 4usize,
        #[cfg(feature = "low-power")]
        stop_mode: crate::rcc::StopMode::Stop1,
    },
    crate::dma::ChannelInfo {
        dma: crate::dma::DmaInfo::Dma(crate::pac::DMA1),
        num: 5usize,
        #[cfg(feature = "low-power")]
        stop_mode: crate::rcc::StopMode::Stop1,
    },
    crate::dma::ChannelInfo {
        dma: crate::dma::DmaInfo::Dma(crate::pac::DMA1),
        num: 6usize,
        #[cfg(feature = "low-power")]
        stop_mode: crate::rcc::StopMode::Stop1,
    },
    crate::dma::ChannelInfo {
        dma: crate::dma::DmaInfo::Dma(crate::pac::DMA1),
        num: 7usize,
        #[cfg(feature = "low-power")]
        stop_mode: crate::rcc::StopMode::Stop1,
    },
    crate::dma::ChannelInfo {
        dma: crate::dma::DmaInfo::Dma(crate::pac::DMA2),
        num: 0usize,
        #[cfg(feature = "low-power")]
        stop_mode: crate::rcc::StopMode::Stop1,
    },
    crate::dma::ChannelInfo {
        dma: crate::dma::DmaInfo::Dma(crate::pac::DMA2),
        num: 1usize,
        #[cfg(feature = "low-power")]
        stop_mode: crate::rcc::StopMode::Stop1,
    },
    crate::dma::ChannelInfo {
        dma: crate::dma::DmaInfo::Dma(crate::pac::DMA2),
        num: 2usize,
        #[cfg(feature = "low-power")]
        stop_mode: crate::rcc::StopMode::Stop1,
    },
    crate::dma::ChannelInfo {
        dma: crate::dma::DmaInfo::Dma(crate::pac::DMA2),
        num: 3usize,
        #[cfg(feature = "low-power")]
        stop_mode: crate::rcc::StopMode::Stop1,
    },
    crate::dma::ChannelInfo {
        dma: crate::dma::DmaInfo::Dma(crate::pac::DMA2),
        num: 4usize,
        #[cfg(feature = "low-power")]
        stop_mode: crate::rcc::StopMode::Stop1,
    },
    crate::dma::ChannelInfo {
        dma: crate::dma::DmaInfo::Dma(crate::pac::DMA2),
        num: 5usize,
        #[cfg(feature = "low-power")]
        stop_mode: crate::rcc::StopMode::Stop1,
    },
    crate::dma::ChannelInfo {
        dma: crate::dma::DmaInfo::Dma(crate::pac::DMA2),
        num: 6usize,
        #[cfg(feature = "low-power")]
        stop_mode: crate::rcc::StopMode::Stop1,
    },
    crate::dma::ChannelInfo {
        dma: crate::dma::DmaInfo::Dma(crate::pac::DMA2),
        num: 7usize,
        #[cfg(feature = "low-power")]
        stop_mode: crate::rcc::StopMode::Stop1,
    },
];
#[derive(Copy, Clone)]
#[repr(u8)]
#[allow(non_camel_case_types)]
pub(crate) enum DmaChannel {
    DMA1_CH0,
    DMA1_CH1,
    DMA1_CH2,
    DMA1_CH3,
    DMA1_CH4,
    DMA1_CH5,
    DMA1_CH6,
    DMA1_CH7,
    DMA2_CH0,
    DMA2_CH1,
    DMA2_CH2,
    DMA2_CH3,
    DMA2_CH4,
    DMA2_CH5,
    DMA2_CH6,
    DMA2_CH7,
}
#[cfg(any(gpdma, lpdma))]
#[allow(unused)]
pub(crate) unsafe fn ringbuffer_table(
    channel: DmaChannel,
) -> &'static mut core::mem::MaybeUninit<crate::dma::Table<crate::dma::LinearItem, 1>> {
    match channel {
        #[allow(unreachable_patterns)]
        _ => unreachable!(),
    }
}
pub const fn gpio_block(port_num: usize) -> crate::pac::gpio::Gpio {
    #[cfg(stm32n6)]
    let port_num = if port_num > 7 { port_num + 5 } else { port_num };
    unsafe { crate::pac::gpio::Gpio::from_ptr((1073872896usize + 1024usize * port_num) as _) }
}
pub const FLASH_BASE: usize = 134217728usize;
pub const FLASH_SIZE: usize = 524288usize;
pub const WRITE_SIZE: usize = 4usize;
pub const FLASH_CONTIGUOUS_REGIONS: [(usize, usize); 1usize] = [(134217728usize, 524288usize)];
