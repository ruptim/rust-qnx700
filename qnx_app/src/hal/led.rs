use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use crate::hal::gpio::{Pin};


pub struct LED {
    pin: Arc<Mutex<Pin>>,
    blink_run: Arc<AtomicBool>,
} 

impl LED {
    pub fn new(pin: Pin) ->Self {
        LED {
            pin: Arc::new(Mutex::new(pin)),
            blink_run: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn on(&self) {
        self.pin.lock().unwrap().set_high();

    }
    pub fn off(&self){
        self.pin.lock().unwrap().set_low();
    }

    pub fn blink(&mut self, freq_ms: u64) {
        self.blink_run.store(true, Ordering::SeqCst);

        let pin = Arc::clone(&self.pin);
        let blink_run = Arc::clone(&self.blink_run);

        thread::spawn(move || {
            let mut state = false;
            while blink_run.load(Ordering::SeqCst) {
                state = match state {
                    true => {
                        pin.lock().ok().expect("Pin not accessable").set_low();
                        false
                    }
                    false => {
                        pin.lock().ok().expect("Pin not accessable").set_high();
                        true
                    }
                };
                thread::sleep(Duration::from_millis(freq_ms));
                
            };
            pin.lock().ok().expect("Pin not accessable").set_low();
        });
        
    }

    pub fn stop_blink(&self) {
        self.blink_run.store(false, Ordering::SeqCst);
    }
}
