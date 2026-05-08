#![allow(dead_code)]

mod examples;

mod hal;
mod com;

use hal::gpio;

use festo_sim::simulation_start;
use libc::{c_int, c_void, sigevent};

#[cfg(target_arch = "x86_64")]
use festo_sim::{
    neutrino::{ interrupt_attach_event, interrupt_unmask},
};

#[cfg(target_arch = "arm")]
use qnx_libs::{interrupt_attach, interrupt_attach_event, interrupt_unmask,interrupt_mask};

use qnx_libs::*;

use std::{
    collections::HashMap,
    sync::{Arc, Mutex, mpsc::channel},
    thread::{self},
    time::Duration,
};


use crate::{com::pubsub::Event, hal::{button::{Button, ButtonEvents}, gpio::{GPIORegister, Peripherals, Port}, interrupt::InterruptHandler}};

// pub const SIGEV_PULSE: i32 = 4;
const INTR_GPIO_PORT0: i32 = 97;

const GPIO0_ADDRESS: usize = 0x44E07000;
const GPIO1_ADDRESS: usize = 0x4804C000;
const GPIO_LENGTH: usize = 0x1000;
const GPIO_SET_DATAOUT: usize = 0x194;
const GPIO_CLEAR_DATAOUT: usize = 0x190;
const LED_GREEN: u32 = 0x12;
const GPIO_RISING_DETECT: usize = 0x148;
const GPIO_IRQSTATUS_SET_1: usize = 0x38;
const GPIO_IRQSTATUS_1: usize = 0x30;

const MOTOR_RIGHT_PIN: u8 = 12;
const LIGHT_BARRIER_FRONT_PIN: u8 = 2;
const LIGHT_BARRIER_HEIGHT_PIN: u8 = 3;
const BUTTON_START_PIN: u8 = 22;

const PULSE_CODE_INTR_POTR0: i8 = 10;
const PULSE_CODE_HELLO: i8 = 1;

fn handle_interrupt(pulse_code: i8, ir_id: i32) {
    let (gpio_bank_address, irq) = match pulse_code {
        PULSE_CODE_INTR_POTR0 => (GPIO0_ADDRESS, INTR_GPIO_PORT0),
        _ => {
            panic!("No gpio bank match for pulse code!")
        }
    };
    let gpio = GPIORegister::new(Port::Port0, gpio_bank_address);

    let reg = gpio.get_pending_interrupts();
    gpio.clear_all_pending_interrupts();

    interrupt_unmask(irq, ir_id); //unmask interrupt.
    println!("Pulse Code: {:}, StatusReg: {:#032b}", pulse_code, reg);
}

fn server(intr_map: Arc<Mutex<HashMap<i8, i32>>>) {
    let attach = name_attach(None, "rust_server", 0).unwrap();

    let mut msg: MsgHeader = Default::default();
    loop {
        let rcvid = msg_receive(attach.chid, &mut msg, None);
        if rcvid < 0 {
            println!("[ERROR] Msg Receive failed!");
            continue;
        }

        if rcvid == 0 {
            match msg.pulse.code {
                PULSE_CODE_INTR_POTR0 => handle_interrupt(
                    PULSE_CODE_INTR_POTR0,
                    intr_map.lock().unwrap()[&PULSE_CODE_INTR_POTR0],
                ),
                _ => {
                    println!("[Server] Pulse Msg: {}", msg.pulse.value());
                }
            }
        }
    }
}



fn bit_mask(x: u32) -> u32 {
    1 << x
}

fn main() {
    simulation_start();
    // simulation_start();
    thread_ctrl(qnx_consts::_NTO_TCTL_IO as i32, None);
    interrupt_enable();

    let registered_intrs = Arc::new(Mutex::new(HashMap::<i8, i32>::new()));

    let ch_id = channel_create(0);
    let con_id = connect_attach(0, 0, ch_id, qnx_consts::_NTO_SIDE_CHANNEL, 0);

    // thread::spawn(move || {
    // // some work here
    //     // let mut event: sigevent = init_pulse_event(con_id,SIGEV_PULSE_PRIO_INHERIT,10,808 as *const i16 as *mut c_void);
    //     // unsafe {sleep(1);}
    //     thread::sleep(Duration::from_millis(3000));
    //     msg_send_pulse(con_id, 0, 10, 808);
    // });

    {
        let intr_map = Arc::clone(&registered_intrs);
        thread::spawn(move || {
            server(intr_map);
        });
    }

    let dp = Peripherals::take().unwrap();
    let mut gpio0 = dp.gpio0.split();
    let mut gpio1 = dp.gpio1.split();
    gpio1.p12.set_high();

    let mut led = hal::led::LED::new(gpio1.p18);
    led.blink(500);


    

    let (s, r) = channel::<Event>();

    let rx = thread::spawn(move || {

        loop {
            match r.recv() {
            Ok(x) => {println!("Received {}",x as u32)},
            Err(_) => {},
            };

        };
        
    }); 


    let mut handler = InterruptHandler::new();
    handler.run_interrupt_handler();

    // let rec_channel = handler.register_interrupt(Port::Port0, BUTTON_START_PIN);
    Button::create(gpio0.p22, None, 
        &mut handler, 
        ButtonEvents{
            pressed: Some(Event::ButtonStartPressed),
            released: Some(Event::ButtonStartReleased),
            short_press: Some(Event::ButtonStartShortPress),
            long_press: Some(Event::ButtonStartLongPress),
            ..Default::default()
            }
        ,
        s.clone()
        
    );
    

    
    
   


    // =========================================
    
    // match rec_channel.recv() {
    //     Ok(x) => { println!("Received Interrupt Notification!!")},
    //     Err(_) => { println!("Received Interrupt Notification --- BUT ERROR!!")},
    // }

    // handler.unregister_interrupt(Port::Port0, BUTTON_START_PIN);
    // match rec_channel.recv() {
    //     Ok(x) => { println!("Received Interrupt Notification 2!!")},
    //     Err(_) => { println!("Received Interrupt Notification --- BUT ERROR!!")},
    // }

    
    // let mut msg: MsgHeader = Default::default();

     loop {
        // gpio1.set_pin_output_high(LED_GREEN);
        // thread::sleep(Duration::from_millis(1000));
        // gpio1.set_pin_output_low(LED_GREEN);
        thread::sleep(Duration::from_millis(5000));
        println!("Hello World!");
        led.stop_blink();
        
    }
}
