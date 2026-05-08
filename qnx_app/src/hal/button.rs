use std::{
    collections::HashMap,
    sync::{
        Arc, atomic::{AtomicBool, Ordering}, mpsc::Sender
    },
    thread::{self, JoinHandle},
    time::{Duration, SystemTime},
};

use timer::Timer;

use crate::{com::pubsub::{Event, Publisher}, hal::{gpio::PinNr, interrupt::InterruptDriven}};

use crate::hal::{gpio::Pin, interrupt::InterruptHandler, led::LED};

#[derive(Default)]
pub struct ButtonEvents {
    pub pressed: Option<Event>,
    pub released: Option<Event>,
    pub long_press: Option<Event>,
    pub short_press: Option<Event>,
}



const BUTTON_LONG_PRESS_TIME_MS: Duration = Duration::from_millis(3000);

pub struct Button {
    pin: Pin,
    state: bool,
    led: Option<LED>,
    press_ts: SystemTime,
    events: ButtonEvents, 
    event_sender: Sender<Event>
    
}

impl Button {
    pub fn create(
        button_pin: Pin,
        led_pin: Option<Pin>,
        irq_handler: &mut InterruptHandler,
        events: ButtonEvents,
        event_sender: Sender<Event>
    ) {
        
        button_pin.set_interrupt(&[super::gpio::InterruptTrigger::RisingEdge, 
            super::gpio::InterruptTrigger::FallingEdge]);

        let b = Button {
            pin: button_pin,
            state: false,
            led: match led_pin {
                Some(p) => Some(LED::new(p)),
                None => None,
            },
            press_ts: SystemTime::now(),
            events,
            event_sender
        };
        irq_handler.register_interrupt(Box::new(b));


    }

    fn send_event(&self, btn_ev: &Option<Event>) {
        if let Some(ev) = btn_ev {
            self.publish( ev);
        }
    }

    
}

impl Publisher for Button {
    fn get_sender(&self) -> &std::sync::mpsc::Sender<Event> {
        return &self.event_sender;
    }
}
impl InterruptDriven for Button {
    fn update(&mut self) {
        /* TODO: possible extension:
            - registering of custom events defined by press duration,e.g:
                - after  3s: SERIVCE_MODE
                - after 10s: RESET
            ...
         */
        let new_state = self.pin.read_input();

        if new_state == 1 {
            self.press_ts = SystemTime::now();
            /* if set, send out "PRESSED" event */
           self.send_event(&self.events.pressed);
        } else {

            self.send_event(&self.events.released);

            if self.press_ts.elapsed().unwrap() < BUTTON_LONG_PRESS_TIME_MS {
                self.send_event(&self.events.short_press);

            } else {
                self.send_event(&self.events.long_press);
            }
        }
    }
    

    
    fn get_pin_nr(&self) -> PinNr {
        self.pin.pin
    }
    
    fn get_port(&self) -> super::gpio::Port {
        self.pin.port
    }
}