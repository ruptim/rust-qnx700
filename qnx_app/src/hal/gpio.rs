#![feature(once_cell_get_mut)]
use std::{fmt, ops::Deref, sync::OnceLock};

#[cfg(target_arch = "x86_64")]
use festo_sim::{
    inout::{in32, out32},
    mman::mmap_device_io,
    neutrino::{interrupt_attach, interrupt_attach_event, interrupt_mask, interrupt_unmask},
};

#[cfg(target_arch = "arm")]
use qnx_libs::{interrupt_attach, interrupt_attach_event, interrupt_mask, interrupt_unmask};

const GPIO_LENGTH: usize = 0x1000;

const GPIO_IRQSTATUS_SET_1: usize = 0x38;
const GPIO_IRQSTATUS_1: usize = 0x30;
const GPIO_LEVEL_DETECT_0: usize = 0x140;
const GPIO_LEVEL_DETECT_1: usize = 0x144;
const GPIO_RISING_DETECT: usize = 0x148;
const GPIO_FALLING_DETECT: usize = 0x14C;

const GPIO_OE: usize = 0x134;

const GPIO_DATAOUT: usize = 0x13C;
const GPIO_SET_DATAOUT: usize = 0x194;
const GPIO_CLEAR_DATAOUT: usize = 0x190;

const GPIO_DATAIN: usize = 0x138;

const GPIO_DEBOUNCE_ENABLE: usize = 0x150;
const GPIO_DEBOUNCINGTIME: usize = 0x154;

#[derive(Hash, Eq, PartialEq, Copy, Clone, Debug)]
pub enum Port {
    Port0,
    Port1,
    Port2,
}

impl fmt::Display for Port {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Port::Port0 => "Port0",
            Port::Port1 => "Port1",
            Port::Port2 => "Port2",
        };
        write!(f, "{}", s)
    }
}

#[doc = "A pin number type."]
pub type PinNr = u8;



#[derive(Clone, Copy)]
pub enum InterruptTrigger {
    RisingEdge,
    FallingEdge,
    LevelDetectLow,
    LevelDetectHigh,
}
impl Deref for InterruptTrigger {
    type Target = usize;

    fn deref(&self) -> &usize {
        match self {
            InterruptTrigger::RisingEdge => &GPIO_RISING_DETECT,
            InterruptTrigger::FallingEdge => &GPIO_FALLING_DETECT,
            InterruptTrigger::LevelDetectLow => &GPIO_LEVEL_DETECT_0,
            InterruptTrigger::LevelDetectHigh => &GPIO_LEVEL_DETECT_1,
        }
    }
}

#[doc = "An abstraction over GPIO register allowing reading and writing operation per pin and full register."]
pub struct GPIORegister {
    port: Port,
    gpio_bank: usize,
}

impl GPIORegister {
    pub fn new(port: Port, address: usize) -> Self {
        Self {
            port,
            gpio_bank: mmap_device_io(GPIO_LENGTH, address as u64),
        }
    }

    pub fn read(&self, offset: usize) -> u32 {
        in32(self.gpio_bank + offset)
    }

    pub fn write(&self, offset: usize, value: u32) {
        let tmp = self.read(offset);
        out32(self.gpio_bank + offset, tmp | value);
    }

    fn set_pin(&self, offset: usize, pin: u8) {
        self.write(offset, 0x1 << pin);
    }

    fn unset_pin(&self, offset: usize, pin: u8) {
        let tmp = self.read(offset);
        out32(self.gpio_bank + offset, tmp & !(0x1 << pin));
    }

    fn read_pin(&self, offset: usize, pin: u8) -> u32 {
        (self.read(offset) >> pin) & 0x1 
    }

    pub fn set_pin_output_high(&self, pin: u8) {
        self.set_pin(GPIO_SET_DATAOUT, pin);
    }

    pub fn set_pin_output_low(&self, pin: u8) {
        self.set_pin(GPIO_CLEAR_DATAOUT, pin);
    }

    pub fn read_pin_input(&self, pin: u8) -> u32 {
        self.read_pin(GPIO_DATAIN, pin)
    }

    #[cfg(target_arch = "arm")]
    pub fn toggle_pin_output(&self, pin: u8) {
        let val = self.read_pin(GPIO_DATAOUT, pin);
        if val == 0 {
            self.set_pin_output_high(pin);
        } else {
            self.set_pin_output_low(pin);
        }
    }

    fn set_interrupt_single(&self, pin: u8) {
        self.set_pin(GPIO_IRQSTATUS_SET_1, pin);
    }

    pub fn clear_interrupt_single(&self, pin: u8) {
        self.unset_pin(GPIO_IRQSTATUS_SET_1, pin);
    }

    fn set_interrupt_trigger(&self, pin: u8, trigger: InterruptTrigger) {
        self.set_pin(*trigger, pin);
    }

    fn clear_interrupt_trigger(&self, pin: u8, trigger: InterruptTrigger) {
        self.unset_pin(*trigger, pin);
    }

    pub fn set_interrupt(&self, pin: u8, triggers: &[InterruptTrigger]) {
        self.set_interrupt_single(pin);
        for t in triggers {
            self.set_interrupt_trigger(pin, *t);
        }
    }

    pub fn unset_interrupt(&self, pin: u8, triggers: &[InterruptTrigger]) {
        self.clear_interrupt_single(pin);
        for t in triggers {
            self.set_interrupt_trigger(pin, *t);
        }
    }

    pub fn clear_all_pending_interrupts(&self) {
        self.write(GPIO_IRQSTATUS_1, u32::MAX);
    }

    pub fn clear_pin_pending_interrupt(&self, pin: u8) {
        self.unset_pin(GPIO_IRQSTATUS_1, pin);
    }

    pub fn get_pending_interrupts(&self) -> u32 {
        self.read(GPIO_IRQSTATUS_1)
    }

    pub fn set_pin_mode(&self, pin: u8, output: bool) {
        if output {
            self.set_pin(GPIO_OE, pin);
        } else {
            self.unset_pin(GPIO_OE, pin);
        }
    }

    #[cfg(target_arch = "arm")]
    pub fn set_pin_debounce(&self, pin: u8) {
        self.set_pin(GPIO_DEBOUNCE_ENABLE, pin);
    }

    #[cfg(target_arch = "arm")]
    /// Sets the debounce time for the gpio port.
    /// Formula: debounce = (time +1) * 31 us
    pub fn set_pin_debounce_time(&self, time_bits: u8) {
        self.write(GPIO_DEBOUNCE_ENABLE, time_bits as u32);
    }
}


#[doc = "A generic pin type allowing configuration, reading and writing."]
pub struct Pin {
    reg: GPIORegister,
    pub pin: PinNr,
    pub port: Port
}

impl Pin {
    pub fn get_pin_nr(&self) -> PinNr {
        self.pin
    }

    pub fn set_mode(&self, output: bool) {
        self.reg.set_pin_mode(self.pin, output);
    }

    pub fn set_high(&self) {
        self.reg.set_pin_output_high(self.pin);
    }

    pub fn set_low(&self) {
        self.reg.set_pin_output_low(self.pin);
    }

    #[cfg(target_arch = "arm")]
    pub fn toggle(&mut self) {
        self.reg.toggle_pin_output(self.pin);
    }

    pub fn read_input(&self) -> u32 {
        self.reg.read_pin_input(self.pin)
    }

    pub fn set_interrupt(&self, triggers: &[InterruptTrigger]) {
        self.reg.set_interrupt(self.pin, triggers);
    }

    pub fn unset_interrupt(&self, triggers: &[InterruptTrigger]) {
        self.reg.unset_interrupt(self.pin, triggers);
    }

    pub fn get_irq(&self) -> bool {
        self.reg.get_pending_interrupts() & (0x1 << self.pin) == 1
    }

    pub fn clear_irqs(&self) {
        self.reg.clear_all_pending_interrupts();
    }

    #[cfg(target_arch = "arm")]
    pub fn set_debounce(&self) {
        self.reg.set_pin_debounce(self.pin);
    }
}


static mut DEVICE_PERIPHERALS: bool = false;

#[doc = "A peripheral wrapper holding all hardware peripherals."]
pub struct Peripherals {
    pub gpio0: GPIO0,
    pub gpio1: GPIO1,
    // pub gpio2: GPIO2,
}
impl Peripherals {
    pub fn take() -> Option<Self> {
        if unsafe { DEVICE_PERIPHERALS } {
            None
        } else {
            Some(unsafe { Peripherals::steal() })
        }
    }

    pub unsafe fn steal() -> Self {
        Peripherals {
            gpio0: GPIO0::new(),
            gpio1: GPIO1::new(),
            // gpio2: GPIO2::new(),
        }
    }
}

const GPIO0_ADDRESS: usize = 0x44E07000;
const GPIO1_ADDRESS: usize = 0x4804C000;
const GPIO2_ADDRESS: usize = 0x481AC000;



pub struct GPIO0 {
    reg: Option<GPIORegister>,
}
impl GPIO0 {
    pub fn new() -> Self {
        GPIO0 {
            reg: Some(GPIORegister::new(Port::Port0,GPIO0_ADDRESS)),
        }
    }
}
impl Deref for GPIO0 {
    type Target = GPIORegister;

    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.reg.as_ref().unwrap()
    }
}

pub struct GPIO1 {
    reg: Option<GPIORegister>,
}
impl GPIO1 {
    pub fn new() -> Self {
        GPIO1 {
            reg: Some(GPIORegister::new(Port::Port1,GPIO1_ADDRESS)),
        }
    }
}
impl Deref for GPIO1 {
    type Target = GPIORegister;

    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.reg.as_ref().unwrap()
    }
}

#[doc = "Creates a module with a `Parts` type and implementation for a given gpio."]
macro_rules! gpio {
    ($GPIOX:ident, $gpiox:ident, $portx:expr, [
        $(($pxi:ident, $i:expr),)+ // Accept pairs: (name, index)
    ]) => {
        /// GPIO
        pub mod $gpiox {
            use crate::hal::gpio::$GPIOX;
            use crate::hal::gpio::Pin;


            // GPIO parts
            #[allow(dead_code)]
            pub struct Parts {
                $(
                    /// Pin
                    pub $pxi: Pin,
                )+
            }

            impl $GPIOX {
                // type Parts = Parts;

               pub fn split(self) -> Parts {
                    Parts {
                        $(
                            $pxi: Pin{reg: $GPIOX::new().reg.unwrap(), pin: $i, port: $portx},
                        )+
                    }
                }
            }

        }
    }
}

gpio!(
    GPIO0,
    gpio0,
    super::Port::Port0,
    [
        (p00, 0),
        (p01, 1),
        (p02, 2),
        (p03, 3),
        (p04, 4),
        (p05, 5),
        (p06, 6),
        (p07, 7),
        (p08, 8),
        (p09, 9),
        (p10, 10),
        (p11, 11),
        (p12, 12),
        (p13, 13),
        (p14, 14),
        (p15, 15),
        (p16, 16),
        (p17, 17),
        (p18, 18),
        (p19, 19),
        (p20, 20),
        (p21, 21),
        (p22, 22),
        (p23, 23),
        (p24, 24),
        (p25, 25),
        (p26, 26),
        (p27, 27),
        (p28, 28),
        (p29, 29),
        (p30, 30),
        (p31, 31),
    ]
);

gpio!(
    GPIO1,
    gpio1,
    super::Port::Port1,
    [
        (p00, 0),
        (p01, 1),
        (p02, 2),
        (p03, 3),
        (p04, 4),
        (p05, 5),
        (p06, 6),
        (p07, 7),
        (p08, 8),
        (p09, 9),
        (p10, 10),
        (p11, 11),
        (p12, 12),
        (p13, 13),
        (p14, 14),
        (p15, 15),
        (p16, 16),
        (p17, 17),
        (p18, 18),
        (p19, 19),
        (p20, 20),
        (p21, 21),
        (p22, 22),
        (p23, 23),
        (p24, 24),
        (p25, 25),
        (p26, 26),
        (p27, 27),
        (p28, 28),
        (p29, 29),
        (p30, 30),
        (p31, 31),
    ]
);
