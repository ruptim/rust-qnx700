use std::sync::mpsc::Sender;

#[derive(Copy,Clone)]
pub enum Event {
    ButtonStartPressed = 0,
    ButtonStartReleased = 1,
    ButtonStartShortPress = 2,
    ButtonStartLongPress = 3,
}

pub trait Publisher{

    fn get_sender(&self) -> &Sender<Event>;

    fn publish(&self, event: &Event) {
        if self.get_sender().send(*event).is_err() {
            println!("[Publisher] Failed to dispatch message.");
        };
    }
}