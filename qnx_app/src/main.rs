
mod examples;

use festo_sim::simulation_start;
use libc::{c_int, c_void, sigevent, sigval};

#[cfg(target_arch = "x86_64")]
use festo_sim::{
    inout::{in32, out32},
    mman::mmap_device_io,
    neutrino::{interrupt_attach, interrupt_attach_event, interrupt_unmask,interrupt_mask},
};

#[cfg(target_arch = "arm")]
use qnx_libs::{interrupt_attach, interrupt_attach_event, interrupt_unmask,interrupt_mask};

use qnx_libs::*;

use std::{
    collections::HashMap,
    sync::{Arc, Mutex, mpsc},
    thread::{self},
    time::Duration,
    vec,
};

use std::sync::mpsc::channel;

// pub const SIGEV_PULSE: i32 = 4;
const INTR_GPIO_PORT0: i32 = 97;

const GPIO0_ADDRESS: u64 = 0x44E07000;
const GPIO1_ADDRESS: u64 = 0x4804C000;
const GPIO_LENGTH: usize = 0x1000;
const GPIO_SET_DATAOUT: usize = 0x194;
const GPIO_CLEAR_DATAOUT: usize = 0x190;
const LED_GREEN: u32 = 0x12;
const GPIO_RISING_DETECT: usize = 0x148;
const GPIO_IRQSTATUS_SET_1: usize = 0x38;
const GPIO_IRQSTATUS_1: usize = 0x30;

const MOTOR_RIGHT_PIN: u32 = 12;
const LIGHT_BARRIER_FRONT_PIN: u32 = 2;
const LIGHT_BARRIER_HEIGHT_PIN: u32 = 3;
const BUTTON_START_PIN: u32 = 22;

const PULSE_CODE_INTR_POTR0: i8 = 10;
const PULSE_CODE_HELLO: i8 = 1;

fn handle_interrupt(pulse_code: i8, ir_id: i32) {
    let (gpio_bank_address, irq) = match pulse_code {
        PULSE_CODE_INTR_POTR0 => (GPIO0_ADDRESS, INTR_GPIO_PORT0),
        _ => {
            panic!("No gpio bank match for pulse code!")
        }
    };
    let gpio_bank = mmap_device_io(GPIO_LENGTH, gpio_bank_address);

    let reg = in32(gpio_bank + GPIO_IRQSTATUS_1);
    out32(gpio_bank + GPIO_IRQSTATUS_1, 0xffffffff); //clear all interrupts.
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

    let gpio_bank_0 = mmap_device_io(GPIO_LENGTH, GPIO0_ADDRESS);
    let gpio_bank_1 = mmap_device_io(GPIO_LENGTH, GPIO1_ADDRESS);

    out32(
        gpio_bank_0 + GPIO_IRQSTATUS_SET_1,
        bit_mask(BUTTON_START_PIN),
    );
    out32(gpio_bank_0 + GPIO_RISING_DETECT, bit_mask(BUTTON_START_PIN));
    println!("Rising: {:#032b}", in32(gpio_bank_0 + GPIO_RISING_DETECT));

    out32(gpio_bank_1 + GPIO_SET_DATAOUT, bit_mask(MOTOR_RIGHT_PIN));

    let conid = name_open("rust_server", 0);

    let mut event: sigevent = sigev_pulse_init(
        conid,
        qnx_consts::SIGEV_PULSE_PRIO_INHERIT as i32,
        PULSE_CODE_INTR_POTR0 as i32,
        0 as *const i16 as *mut c_void,
    );
    let ir_id = interrupt_attach_event(INTR_GPIO_PORT0 as c_int, &event as *const _, 0);
    registered_intrs
        .lock()
        .unwrap()
        .insert(PULSE_CODE_INTR_POTR0, ir_id);

    // =========================================


    // let mut msg: MsgHeader = Default::default();

     loop {
        out32(gpio_bank_1 + GPIO_SET_DATAOUT, bit_mask(LED_GREEN));
        thread::sleep(Duration::from_millis(1000));
        out32(gpio_bank_1 + GPIO_CLEAR_DATAOUT, bit_mask(LED_GREEN));
        thread::sleep(Duration::from_millis(1000));
        println!("Hello World!");
    }
}
