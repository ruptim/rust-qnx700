use std::mem::replace;

use crate::hal::gpio::GPIORegister;

const GPIO0_ADDRESS: usize = 0x44E07000;
const GPIO1_ADDRESS: usize = 0x4804C000;
const GPIO2_ADDRESS: usize = 0x481AC000;

// struct HAL {
//     gpio0: Option<GPIORegister>,
//     gpio1: Option<GPIORegister>,
//     gpio2: Option<GPIORegister>,
// }

// impl HAL {
//     fn gpio0(&mut self) -> &GPIORegister {
//         if self.gpio0.is_none() {
//             self.gpio0 = Some(GPIORegister::new(GPIO0_ADDRESS));
//         }
//         self.gpio0.as_ref().unwrap()
//     }
//     fn gpio1(&mut self) -> GPIORegister {
//         let p = replace(&mut self.gpio1, None);
//         p.unwrap()
//     }
//     fn gpio2(&mut self) -> GPIORegister {
//         let p = replace(&mut self.gpio2, None);
//         p.unwrap()
//     }
// }

// pub struct HAL {
// }
// impl HAL {
//     pub fn gpio0() -> GPIORegister {
//         GPIORegister::new(GPIO0_ADDRESS)
//     }
//     pub fn gpio1() -> GPIORegister {
//       GPIORegister::new(GPIO1_ADDRESS)
//     }
//     pub fn gpio2() -> GPIORegister {
//         GPIORegister::new(GPIO2_ADDRESS)
//     }
// }

// TODO: if ambitious, implement it like the hal crates do it, per pin, so take ownership of a pin.
