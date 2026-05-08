use std::{
    collections::HashMap,
    ffi::{c_int, c_void},
    fmt,
    sync::{
        atomic::AtomicBool,
        mpsc::{channel, Receiver, Sender},
        Arc, Mutex,
    },
};

#[cfg(target_arch = "x86_64")]
use festo_sim::neutrino::interrupt_attach_event;
use festo_sim::neutrino::interrupt_unmask;

use libc::sigevent;
#[cfg(target_arch = "arm")]
use qnx_libs::interrupt_attach_event;

use qnx_libs::{
    channel_create, connect_attach, msg_receive, msg_receive_pulse, qnx_consts, sigev_pulse_init,
    MsgHeader,
};

use crate::{com::pubsub::Event, hal::gpio::{self, Peripherals, PinNr, Port}};



pub trait InterruptDriven: Send + Sync{
   fn update(&mut self); 
   fn get_pin_nr(&self) -> PinNr;
   fn get_port(&self) -> Port;
}



#[derive(Hash, Eq, PartialEq)]
struct RecKey(Port, PinNr);
impl fmt::Display for RecKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}, p{}", self.0, self.1)
    }
}

const PULSE_CODE_INTR_POTR0: i8 = 0;
const PULSE_CODE_INTR_POTR1: i8 = 1;
const PULSE_CODE_INTR_POTR2: i8 = 2;

struct RecEntry(i32, Sender<()>);

pub struct InterruptHandler {
    // receipients: Mutex<HashMap<RecKey,Sender<()>>>,
    receipients: Arc<Mutex<HashMap<Port, HashMap<PinNr, Box<dyn InterruptDriven>>>>>,
    intr_ids: Arc<Mutex<HashMap<Port, i32>>>,
    run: Arc<AtomicBool>,
    conid: i32,
    chid: i32,
}

impl InterruptHandler {
    const PULSE_CODE_INTR_POTR0: i32 = 0;
    const PULSE_CODE_INTR_POTR1: i32 = 1;
    const PULSE_CODE_INTR_POTR2: i32 = 2;

    const INTR_GPIO_PORT0: i32 = 97;
    const INTR_GPIO_PORT1: i32 = 99;
    const INTR_GPIO_PORT2: i32 = 33;

    pub fn new() -> Self {
        let chid = channel_create(0);
        if chid < 0 {
            panic!("[InterruptHanlder] Could not create QNX Channel!");
        }
        let conid = connect_attach(0, 0, chid, qnx_consts::_NTO_SIDE_CHANNEL, 0);
        if conid < 0 {
            panic!("[InterruptHanlder] Could not attach to QNX Channel!");
        }

        let mut m = HashMap::new();
        m.insert(Port::Port0, HashMap::new());
        m.insert(Port::Port1, HashMap::new());
        m.insert(Port::Port2, HashMap::new());

        InterruptHandler {
            receipients: Arc::new(Mutex::new(m)),
            intr_ids: Arc::new(Mutex::new(HashMap::new())),
            run: Arc::new(AtomicBool::new(false)),
            chid,
            conid,
        }
    }

    pub fn register_interrupt(&mut self, sensor: Box<dyn InterruptDriven>) {
        
        
        self.register_innterrupt_attach(sensor.get_port());

        if let Some(m) = self.receipients.lock().unwrap().get_mut(&sensor.get_port()) {
            m.insert(sensor.get_pin_nr(), sensor);
        }

    }

    pub fn unregister_interrupt(&mut self, port: Port, pin: PinNr) {
        self.receipients.lock().unwrap().get_mut(&port).map(|m| {
            m.remove_entry(&pin);
        });
    }

    fn register_innterrupt_attach(&self, port: Port) {
        if !self.intr_ids.lock().unwrap().contains_key(&port) {
            let (irqr, code) = match port {
                Port::Port0 => (Self::INTR_GPIO_PORT0, Self::PULSE_CODE_INTR_POTR0),
                Port::Port1 => (Self::INTR_GPIO_PORT1, Self::PULSE_CODE_INTR_POTR1),
                Port::Port2 => (Self::INTR_GPIO_PORT2, Self::PULSE_CODE_INTR_POTR2),
            };

            let event: sigevent = sigev_pulse_init(
                self.conid,
                qnx_libs::qnx_consts::SIGEV_PULSE_PRIO_INHERIT as i32,
                code,
                0 as *const i16 as *mut c_void,
            );
            let ir_id = interrupt_attach_event(irqr as c_int, &event as *const _, 0);
            self.intr_ids.lock().unwrap().insert(port, ir_id);
        }
    }

    pub fn get_irq_port(code: i8) -> (Option<Port>, i32) {
        match code {
            PULSE_CODE_INTR_POTR0 => (Some(Port::Port0), Self::INTR_GPIO_PORT0),
            PULSE_CODE_INTR_POTR1 => (Some(Port::Port1), Self::INTR_GPIO_PORT1),
            PULSE_CODE_INTR_POTR2 => (Some(Port::Port2), Self::INTR_GPIO_PORT2),
            _ => (None, -1),
        }
    }

    pub fn run_interrupt_handler(&mut self) {
        let subscribers = Arc::clone(&self.receipients);
        let intr_ids = Arc::clone(&self.intr_ids);
        let chid = self.chid.clone();

        std::thread::spawn(move || {
            let dp = Peripherals::take().unwrap();
            let gpio0 = dp.gpio0;
            let gpio1 = dp.gpio1;
            // let gpio2 = dp.gpio2;

            loop {
                let mut msg = MsgHeader::default();
                let rcvid = msg_receive_pulse(chid, &mut msg, None);

                if rcvid < 0 {
                    println!("[InterruptHandler] MsgReceivePulse failed!");
                } else if rcvid == 0 {
                    let (Some(port), intr) = InterruptHandler::get_irq_port(msg.pulse.code) else {
                        println!("[InterruptHandler] Received unexpected pulse code.");
                        continue;
                    };
                    /* get status register and reset it  */
                    let status_reg = match port {
                        Port::Port0 => {
                            let s = gpio0.get_pending_interrupts();
                            gpio0.clear_all_pending_interrupts();
                            s
                        }
                        Port::Port1 => {
                            let s = gpio1.get_pending_interrupts();
                            gpio1.clear_all_pending_interrupts();
                            s
                        }
                        Port::Port2 => todo!(),
                    };
                    /* unmask the interrupt */
                    let intr_id =
                        intr_ids.lock().unwrap().get(&port).cloned().expect(
                            "[InterruptHandler] Interrupt numbers map was not initialized!",
                        );
                    interrupt_unmask(intr, intr_id);



                    /* notify all registersed pins that are pending */
                    if let Some(subs) = subscribers.lock().unwrap().get_mut(&port) {
                        if subs.len() == 0 {break;}
                        
                        for i in 0..u32::BITS-1 {
                            if status_reg & (0x1 << i) == 0 { continue;}

                            if let Some(s) = subs.get_mut(&(i as u8)) {
                                s.update();
                                
                            }
                        }
                    }

                    
                }
            }
        });
    }
}
