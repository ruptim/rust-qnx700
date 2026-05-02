// mod bindings;
// use bindings::*;
// use qnx_libs::sigevent;

// This macro tells the compiler to look in the build output directory
// and include the generated file right here.

mod sim_bindings {
    use libc::sigevent;

    include!(concat!(env!("OUT_DIR"), "/bindings.rs"));
    
}
///  Important: these functions in the original simulation code need to be declared as 'extern "C"' to be linked correctly!

// pub trait SimConfExt {
//     fn as_int(self) -> i32;
// }

// impl SimConfExt for sim_bindings::SimConfCodes {
//     fn as_int(self) -> i32 {
//         self as i32
//     }
// }
/* puts the code into the section for dynamic initialization of non-local variables  */
#[unsafe(link_section = ".init_array")]
#[used]
static INIT: extern "C" fn() = simulation_start_safe;

extern "C" fn simulation_start_safe() {
    // if cfg!(feature = "show-actions") {
    //     simconfig_activate_param(sim_bindings::SimConfCodes::ShowActions);
    // } else {
    //     simconfig_deactivate_param(sim_bindings::SimConfCodes::ShowActions);
    // }

    // if cfg!(feature = "show-actuators") {
    //     simconfig_activate_param(sim_bindings::SimConfCodes::ShowActuators);
    // } else {
    //     simconfig_deactivate_param(sim_bindings::SimConfCodes::ShowActuators);
    // }

    // if cfg!(feature = "show-cycle-duration") {
    //     simconfig_activate_param(sim_bindings::SimConfCodes::ShowCycleDuration);
    // } else {
    //     simconfig_deactivate_param(sim_bindings::SimConfCodes::ShowCycleDuration);
    // }

    // if cfg!(feature = "show-positions") {
    //     simconfig_activate_param(sim_bindings::SimConfCodes::ShowPositions);
    // } else {
    //     simconfig_deactivate_param(sim_bindings::SimConfCodes::ShowPositions);
    // }

    // if cfg!(feature = "show-report") {
    //     simconfig_activate_param(sim_bindings::SimConfCodes::ShowReport);
    // } else {
    //     simconfig_deactivate_param(sim_bindings::SimConfCodes::ShowReport);
    // }

    // if cfg!(feature = "show-roi") {
    //     simconfig_activate_param(sim_bindings::SimConfCodes::ShowROI);
    // } else {
    //     simconfig_deactivate_param(sim_bindings::SimConfCodes::ShowROI);
    // }

    // if cfg!(feature = "show-sensors") {
    //     simconfig_activate_param(sim_bindings::SimConfCodes::ShowSensors);
    // } else {
    //     simconfig_deactivate_param(sim_bindings::SimConfCodes::ShowSensors);
    // }

    // if cfg!(feature = "show-timestamp") {
    //     simconfig_activate_param(sim_bindings::SimConfCodes::ShowTimestamp);
    // } else {
    //     simconfig_deactivate_param(sim_bindings::SimConfCodes::ShowTimestamp);
    // }

    unsafe {
        println!("Rust - Sim Started");
        sim_bindings::simulationStart();
    }
}

/* function to start the function by hand */
pub fn simulation_start() {
    simulation_start_safe();
}

// // static SIM_STARTED: fn() = simulation_start;
// pub fn simconfig_activate_param(parameter_code: sim_bindings::SimConfCodes) {
//     unsafe { sim_bindings::simconfig_activate_parameter(parameter_code) };
// }

// pub fn simconfig_deactivate_param(parameter_code: sim_bindings::SimConfCodes) {
//     unsafe { sim_bindings::simconfig_deactivate_parameter(parameter_code) };
// }

pub mod inout {
    use crate::sim_bindings;

    pub fn out32(addr: usize, value: u32) {
        unsafe {
            sim_bindings::simqnx_Out32(addr, value);
        }
    }

    pub fn in32(addr: usize) -> u32 {
        unsafe { sim_bindings::simqnx_In32(addr) }
    }
}

pub mod mman {
    use crate::sim_bindings;
    pub fn mmap_device_io(len: usize, io: u64) -> usize {
        unsafe { sim_bindings::simqnx_mmap_device_io(len, io) }
    }
}

pub mod neutrino {
    use crate::sim_bindings;
    use libc::{c_int,c_uint, c_void};

    pub fn interrupt_attach_event(intr: c_int, event: *const libc::sigevent, flags: u32) -> c_int {
        unsafe {
            sim_bindings::simInterruptAttachEvent(
                intr as c_int,
                event,
                flags as c_uint,
            )
        }
    }

    pub fn interrupt_attach<T>(
        intr: i32,
        handler: unsafe extern "C" fn(__area: *mut c_void, __id: c_int) -> *const libc::sigevent,
        com_area: Option<&mut T>,
        flags: u32,
    ) -> c_int {
        let (area_ptr, area_size) = match com_area {
            Some(data) => (
                data as *mut T as *mut c_void,
                std::mem::size_of::<T>() as c_int, // Get size of the struct/type
            ),
            None => (std::ptr::null_mut(), 0),
        };

        unsafe {
            sim_bindings::simInterruptAttach(
                intr as c_int,
                Some(handler),
                area_ptr,
                area_size, 
                flags as c_uint,
            )
        }
    }

    pub fn interrupt_unmask(intr: c_int, id: c_int) -> c_int {
        unsafe { sim_bindings::simInterruptUnmask(intr, id) }
    }

    pub fn interrupt_mask(intr: c_int, id: c_int) -> c_int {
        unsafe { sim_bindings::simInterruptMask(intr, id) }
    }
}
