use std::{collections::HashMap, sync::{Arc, Mutex, mpsc::{SendError, Sender, channel}}, thread};



pub struct Event(u32);


pub trait InterruptDriven: Send + Sync{
   fn update(&mut self); 
}


struct Handler {
    // receipients: HashMap<u8,Arc<Mutex<Box<dyn InterruptDriven>>>>,
    receipients: HashMap<u8,Box<dyn InterruptDriven>>,
} 
impl Handler {

    pub fn register(&mut self, key: u8, rec: Box<dyn InterruptDriven>) {
        self.receipients.insert(key, rec);
    }   

    pub fn notify(&mut self) {
        for (k,i) in self.receipients.iter_mut() {
            i.update();
        }
    }


}



struct Sensor {
    state: u32,
    sender: Sender<Event>
}

impl Sensor {
    pub fn new(state: u32, sender: Sender<Event>, handler: &mut Handler) {
        let b = Sensor {
            state: state.clone(),
            sender
        };
        // let b2: Arc<Mutex<Box<dyn InterruptDriven>>> = Arc::new(Mutex::new(Box::new(b)));

        handler.register(state as u8,Box::new(b));

        // b
    }
}

impl InterruptDriven for Sensor {
    fn update(&mut self) {
        self.sender.send(Event(self.state )).expect("Opsee!");

    }
}


fn main() {
    println!("Hello, world! {}, {}",0x1 << 22 , 4194304 >> 22);

    let (s, r) = channel::<Event>();

    let rx = thread::spawn(move || {

        loop {
            match r.recv() {
            Ok(x) => {println!("Received {}",x.0)},
            Err(_) => {},
            };

        };
        
    });

    
    let mut handler = Handler {receipients: HashMap::new()};

    let s1 = Sensor::new( 42, s.clone(), &mut handler);
    let s2 = Sensor::new(69,s.clone(), &mut handler);

    
    // handler.register( 0,Box::new(s1));
    // handler.register( 1,Box::new(s2));
    
    handler.notify();

    rx.join().unwrap();


}
