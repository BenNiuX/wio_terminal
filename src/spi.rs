use atsamd_hal::clock::GenericClockController;
use atsamd_hal::ehal;
use atsamd_hal::ehal::delay::DelayNs;
use atsamd_hal::ehal::digital::OutputPin;
use atsamd_hal::ehal::spi::{Phase, Polarity, SpiBus, SpiDevice};
use atsamd_hal::ehal_nb::serial::Write;
use atsamd_hal::pac::Mclk;
use atsamd_hal::sercom::spi::{self, Spi};
use atsamd_hal::sercom::{IoSet6, Sercom5};
use atsamd_hal::time::Hertz;
use atsamd_hal::typelevel::NoneT;
use display_interface_spi::SPIInterface;
use embedded_hal_bus::spi as bspi;

use super::pins::aliases::*;

/// SPI pins (uses `SERCOM5`)
pub struct SpiInterface {
    /// SPI MISO pin
    pub miso: SpiMisoReset,

    /// SPI MOSI pin
    pub mosi: SpiMosiReset,

    /// SPI SCK pin
    pub sck: SpiSckReset,

    /// SPI CS
    pub cs: SpiCsReset,
}

pub type SpiPads = spi::Pads<Sercom5, IoSet6, SpiMiso, SpiMosi, SpiSck, NoneT>;
pub type SpiSpi = spi::Spi<spi::Config<SpiPads>, spi::Duplex>;

use atsamd_hal::ehal::spi::{ErrorType as SpiErrorType, Operation};

impl SpiInterface {
    /// Initialize the SPI interface and its corresponding SPI bus peripheral. Return
    /// a tuple containing the configured SPI device and chip select pin.
    /// The SPI device is configured for the given baud rate, SPI mode, and bit order.
    pub fn init(
        self,
        clocks: &mut GenericClockController,
        sercom5: Sercom5,
        mclk: &mut Mclk,
        baud: Hertz,
        spi_mode: ehal::spi::Mode,
        bit_order: spi::BitOrder,
    ) -> Result<(SpiSpi, SpiCs), ()> {
        // Initialize the SPI peripherial on the configured pins, using SERCOM5.
        // Use gclk1 as the clock source for the SPI peripheral.
        let gclk = clocks.gclk1();
        let clock = &clocks.sercom5_core(&gclk).ok_or(())?;
        let pads = spi::Pads::default()
            .data_out(self.mosi)
            .data_in(self.miso)
            .sclk(self.sck);
        let spi = spi::Config::new(mclk, sercom5, pads, clock.freq())
            .spi_mode(spi_mode)
            .bit_order(bit_order)
            .baud(baud)
            .enable();

        // Configure the chip select pin as push-pull output.
        let mut cs = self.cs.into_push_pull_output();

        cs.set_high().ok();

        Ok((spi, cs))
    }
}
