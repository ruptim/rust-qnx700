fn bit_mask(x: u32) -> u32 {
    1 << x
}

pub mod isr_rust_channels {

    use libc::{c_int, c_void, sigevent};
    use std::sync::{mpsc, mpsc::channel, Arc, Mutex};

    #[cfg(target_arch = "x86_64")]
    use festo_sim::{
        inout::{in32, out32},
        mman::mmap_device_io,
        neutrino::{interrupt_attach, interrupt_mask, interrupt_unmask},
    };

    #[cfg(target_arch = "arm")]
    use qnx_libs::{
        in32, interrupt_attach, interrupt_mask, interrupt_unmask, mmap_device_io, out32,
    };

    const INTR_GPIO_PORT0: i32 = 97;

    const GPIO0_ADDRESS: u64 = 0x44E07000;
    const GPIO_LENGTH: usize = 0x1000;
    const GPIO_RISING_DETECT: usize = 0x148;
    const GPIO_IRQSTATUS_SET_1: usize = 0x38;
    const GPIO_IRQSTATUS_1: usize = 0x30;

    const BUTTON_START_PIN: u32 = 22;
    const PULSE_CODE_INTR_POTR0: i8 = 10;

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

    unsafe extern "C" fn rust_channel_isr(area: *mut c_void, id: c_int) -> *const sigevent {
        // TODO: pass a struct containing the interrupt number and the sender.
        interrupt_mask(INTR_GPIO_PORT0, id);
        let sender = &mut *(area as *mut mpsc::Sender<i32>);

        let _ = sender.send(id);

        std::ptr::null()
    }

    fn server_channel(
        channel_rx: mpsc::Receiver<i32>,
        intr_map: Arc<Mutex<std::collections::HashMap<i32, i32>>>,
    ) {
        loop {
            match channel_rx.recv() {
                Ok(val) => {
                    println!("[SERVER-C] Msg: {}", val);
                    match intr_map.lock().unwrap().get(&val) {
                        Some(pulse_code) => handle_interrupt(*pulse_code as i8, val),
                        None => {}
                    }
                }
                Err(_) => {
                    println!("[ERROR] Channel Server could not receive message!")
                }
            }
        }
    }

    pub fn example_isr_with_rust_channel() {
        let gpio_bank_0 = mmap_device_io(GPIO_LENGTH, GPIO0_ADDRESS);

        let tmp = in32(gpio_bank_0 + GPIO_IRQSTATUS_SET_1);
        out32(
            gpio_bank_0 + GPIO_IRQSTATUS_SET_1,
            crate::bit_mask(BUTTON_START_PIN) | tmp,
        );
        let tmp = in32(gpio_bank_0 + GPIO_RISING_DETECT);
        out32(
            gpio_bank_0 + GPIO_RISING_DETECT,
            crate::bit_mask(BUTTON_START_PIN) | tmp,
        );

        let registered_intrs_channel =
            Arc::new(Mutex::new(std::collections::HashMap::<i32, i32>::new()));
        let (mut sender, receiver) = channel::<i32>();

        let ir_id = interrupt_attach(INTR_GPIO_PORT0, rust_channel_isr, Some(&mut sender), 0);
        registered_intrs_channel
            .lock()
            .unwrap()
            .insert(ir_id, PULSE_CODE_INTR_POTR0 as i32);

        {
            let intr_map = Arc::clone(&registered_intrs_channel);
            std::thread::spawn(move || {
                server_channel(receiver, intr_map);
            });
        }

        loop {}
    }
}

pub mod interrupt_attach {

    use libc::{c_int, c_void, sigevent};

    #[cfg(target_arch = "x86_64")]
    use festo_sim::{
        inout::{in32, out32},
        mman::mmap_device_io,
        neutrino::{interrupt_attach, interrupt_unmask},
    };

    #[cfg(target_arch = "arm")]
    use qnx_libs::{interrupt_attach, interrupt_unmask};

    const INTR_GPIO_PORT0: i32 = 97;

    const GPIO0_ADDRESS: u64 = 0x44E07000;
    const GPIO_LENGTH: usize = 0x1000;
    const GPIO_RISING_DETECT: usize = 0x148;
    const GPIO_IRQSTATUS_SET_1: usize = 0x38;
    const GPIO_IRQSTATUS_1: usize = 0x30;

    const BUTTON_START_PIN: u32 = 22;

    pub fn example_use_interrupt_attach() {
        unsafe extern "C" fn isr(area: *mut c_void, id: c_int) -> *const sigevent {
            // 1. Convert area back to a Rust type if needed
            // let event = &mut *(area as *mut sigevent);
            let port_nr = *(area as *mut i32);
            // 2. Logic to handle the interrupt

            // 3. Return a pointer to a sigevent (or null if no event is needed)

            let gpio_bank_address = match port_nr {
                INTR_GPIO_PORT0 => GPIO0_ADDRESS,
                _ => {
                    panic!("No gpio bank match for pulse code!")
                }
            };
            let gpio_bank = mmap_device_io(GPIO_LENGTH, gpio_bank_address);

            let reg = in32(gpio_bank + GPIO_IRQSTATUS_1);
            out32(gpio_bank + GPIO_IRQSTATUS_1, 0xffffffff); //clear all interrupts.
            interrupt_unmask(port_nr, id); //unmask interrupt.
            println!("Port Code: {:}, StatusReg: {:#032b}", port_nr, reg);

            std::ptr::null()
            // event
        }

        let gpio_bank_0 = mmap_device_io(GPIO_LENGTH, GPIO0_ADDRESS);

        let tmp = in32(gpio_bank_0 + GPIO_IRQSTATUS_SET_1);
        out32(
            gpio_bank_0 + GPIO_IRQSTATUS_SET_1,
            crate::bit_mask(BUTTON_START_PIN) | tmp,
        );
        let tmp = in32(gpio_bank_0 + GPIO_RISING_DETECT);
        out32(
            gpio_bank_0 + GPIO_RISING_DETECT,
            crate::bit_mask(BUTTON_START_PIN) | tmp,
        );

        interrupt_attach(INTR_GPIO_PORT0, isr, Some(&mut INTR_GPIO_PORT0.clone()), 0);
        /* only works if it doesn't leave the scope and the 'INTR_GPIO_PORT0.clone()' is invalid, leading to a missing port_nr in isr. */
        loop {}
    }
}
