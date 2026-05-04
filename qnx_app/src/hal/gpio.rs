#![feature(once_cell_get_mut)]
use std::{ops::Deref, sync::OnceLock};

#[cfg(target_arch = "x86_64")]
use festo_sim::{
    inout::{in32, out32},
    mman::mmap_device_io,
    neutrino::{interrupt_attach, interrupt_attach_event, interrupt_unmask,interrupt_mask},
};

#[cfg(target_arch = "arm")]
use qnx_libs::{interrupt_attach, interrupt_attach_event, interrupt_unmask,interrupt_mask};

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


#[derive(Clone,Copy)]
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

pub struct GPIORegister {
    gpio_bank: usize
}

impl GPIORegister {
    pub fn new(address: usize) -> Self {
        Self { gpio_bank: mmap_device_io(GPIO_LENGTH, address as u64) }
        }

    pub fn read(&self, offset: usize) -> u32 {
        in32(self.gpio_bank+offset)
    }

    pub fn write(&self, offset: usize, value: u32){
        let tmp = self.read(offset);
        out32(self.gpio_bank + offset, tmp | value);
    }

    fn set_pin(&self, offset: usize, pin: u32){
        self.write(offset,0x1 << pin);
    }

    fn unset_pin(&self, offset: usize, pin: u32){
        let tmp = self.read(offset);
        out32(self.gpio_bank + offset, tmp & !(0x1 << pin));
    }

    fn read_pin(&self, offset: usize, pin: u32) -> u32{
        self.read(offset) & (0x1 << pin)
    }


    pub fn set_pin_output_high(&self,pin: u32){
        self.set_pin(GPIO_SET_DATAOUT, pin);
    }

    pub fn set_pin_output_low(&self,pin: u32){
        self.set_pin(GPIO_CLEAR_DATAOUT, pin);
    }

    pub fn read_pin_input(&self,pin: u32)-> u32{
        self.read_pin(GPIO_DATAIN, pin) & (0x1 << pin)
    }


    #[cfg(target_arch = "arm")]
    pub fn toggle_pin_output(&self, pin: u32){
        let val = self.read_pin(GPIO_DATAOUT, pin);
        if val == 0 {
            self.set_pin_output_high(pin);
        }else {
            self.set_pin_output_low(pin);   
        }
    }


    fn set_interrupt_single(&self, pin: u32){
        self.set_pin(GPIO_IRQSTATUS_SET_1, pin);
    }

    pub fn clear_interrupt_single(&self, pin: u32){
        self.unset_pin(GPIO_IRQSTATUS_SET_1, pin);
    }

    fn set_interrupt_trigger(&self,pin: u32, trigger: InterruptTrigger){
        self.set_pin(*trigger, pin);
    }

    fn clear_interrupt_trigger(&self,pin: u32, trigger: InterruptTrigger){
        self.unset_pin(*trigger, pin);
    }

    pub fn set_interrupt(&self, pin: u32, triggers: &[InterruptTrigger]){
        self.set_interrupt_single(pin);
        for t in triggers {
            self.set_interrupt_trigger(pin, *t);
        }
    }

    pub fn clear_interrupt(&self, pin: u32, triggers: &[InterruptTrigger]){
        self.clear_interrupt_single(pin);
        for t in triggers {
            self.set_interrupt_trigger(pin, *t);
        }
    }

    pub fn clear_all_pending_interrupts(&self){
        self.write(GPIO_IRQSTATUS_1, u32::MAX);
    }

    pub fn get_pending_interrupts(&self) -> u32 {
        self.read(GPIO_IRQSTATUS_1)
    }


    pub fn set_pin_mode(&self,pin: u32, output: bool){
        self.set_pin(GPIO_OE, pin);
    }

    pub fn set_pin_debounce(&self, pin: u32){
        self.set_pin(GPIO_DEBOUNCE_ENABLE, pin);
    }

    /// Sets the debounce time for the gpio port.
    /// Formula: debounce = (time +1) * 31 us
    pub fn set_pin_debounce_time(&self, time_bits: u8){
        self.write(GPIO_DEBOUNCE_ENABLE, time_bits as u32);
    }



}
