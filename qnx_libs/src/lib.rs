use core::{default::Default, option::Option::None};
use core::fmt::Debug;
use std::ffi::CString;
use std::os::nto;
use std::ptr;
use std::{
    arch::asm,
    os::raw::{c_char, c_int, c_long, c_short, c_uint, c_void},
};

use libc::{ChannelCreate, ChannelDestroy, sigval, sigevent};


#[cfg(target_pointer_width = "32")]
pub const SIGEV_PULSE: i32 = 4; // SIGEV_PULSE_32 = 4

#[cfg(target_pointer_width = "64")]
pub const SIGEV_PULSE: i32 = 0x80 | 4; // ( SIGEV_64BIT | SIGEV_PULSE_32)

#[repr(C)]
pub struct MsgInfo {
    pub nd: c_uint,        // _Uint32t
    pub srcnd: c_uint,     // _Uint32t
    pub pid: c_int,        // pid_t
    pub tid: c_int,        // _Int32t
    pub chid: c_int,       // _Int32t
    pub scoid: c_int,      // _Int32t
    pub coid: c_int,       // _Int32t
    pub priority: c_short, // _Int16t
    pub flags: c_short,    // _Int16t
    pub msglen: c_long,    // _Ssize64t
    pub srcmsglen: c_long, // _Ssize64t
    pub dstmsglen: c_long, // _Ssize64t
    pub type_id: c_uint,   // _Uint32t
    pub reserved: c_uint,  // _Uint32t
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct Pulse {
    pub mtype: u16,    // _Uint16t (using c_uint for 16-bit unsigned)
    pub subtype: u16,  // _Uint16t (using c_uint for 16-bit unsigned)
    pub code: i8,      // _Int8t (using c_uchar for 8-bit signed)
    pub zero: [u8; 3], // _Uint8t (array of 3 unsigned 8-bit)
    pub value: sigval, // union sigval (define this struct below)
    pub scoid: i32,    // _Int32t (using c_int for 32-bit signed)
}
impl core::fmt::Display for Pulse {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "Type:{}, SType:{}, Code:{}, Value:{}",
            self.mtype,
            self.subtype,
            self.code,
            unsafe { self.value.sival_ptr as usize as i32 }
        )
    }
}
impl Default for Pulse {
    fn default() -> Self {
        Self { mtype: Default::default(), subtype: Default::default(), code: Default::default(), zero: Default::default(), value:unsafe {std::mem::zeroed()}, scoid: Default::default() }
    }
}

impl Pulse {
    pub fn value(self) -> i32 {
        self.value.sival_ptr as usize as i32
    }
}

pub fn sigev_pulse_init(
    coid: c_int, 
    priority: c_int, 
    code: c_int, 
    value: *mut c_void
) -> sigevent {
    let mut event: sigevent = unsafe { std::mem::zeroed() };

   // 1. Set the public fields normally
    event.sigev_notify = SIGEV_PULSE;
    event.sigev_signo = coid;
    event.sigev_value.sival_ptr = value;

    // 2. Access the private __sigev_un2 field via pointer arithmetic
    // We treat the event pointer as a pointer to 8-byte blocks (usize)
    // sigev_notify + padding (8 bytes) = index 0
    // sigev_signo + padding (8 bytes) = index 1
    // sigev_value (8 bytes)           = index 2
    // __sigev_un2 (8 bytes)           = index 3
    unsafe {
        // 1. Get a raw pointer to the struct first (event is &mut sigevent)
        // 2. Then cast that pointer to a *mut usize
        let base_ptr = &mut event as *mut libc::sigevent as *mut usize;
        
        // Offset 3 (24 bytes in) is our target
        let un2_ptr = base_ptr.add(3); 
        
        let packed_value = ((priority as u16 as usize) << 16) | (code as u16 as usize);
        
        *un2_ptr = packed_value;
    }

    event
}




#[repr(C)]
#[derive(Debug, Copy, Clone, Default)]
pub struct dispatch_t {}

#[repr(C)]
#[derive(Debug, Copy, Clone, Default)]
pub struct name_attach_t {
    pub dpp: *mut dispatch_t,
    pub chid: c_int,
    pub mntid: c_int,
    pub zero: [c_int;2]
}

#[repr(C)]
#[derive(Debug, Copy, Clone, Default)]
pub struct MsgHeader {
    pub pulse: Pulse,
    pub msg_type: u8, // Use c_uchar for uint8_t
    pub msg_length: i32, // Use c_int for int32_t
}


// // Define pthread_attr_t if needed
// #[repr(C)]
// pub struct pthread_attr_t {
//     // Define the fields of pthread_attr_t according to your needs
// }

// #[repr(C)]
// pub struct PthreadT {
//     pub __data: [u8; 56], // Placeholder for the internal data structure
// }

// // Define the pthread_attr_t type
// #[repr(C)]
// pub struct PthreadAttrT {
//     pub __size: [u8; 36], // Placeholder for the internal data structure
// }

// // Define the return type for pthread_create
// pub type PthreadCreateResult = c_int;

mod qnxffi{
    use std::ffi::{c_int,c_uint, c_void, c_char};

    use crate::{dispatch_t, name_attach_t};

    #[link(name = "c")]
    unsafe extern "C" {
        // pub fn printf(format: *const c_char, ...) -> c_int;
        // pub fn ChannelCreate(__flags: c_uint) -> c_int;
        // /* int MsgReceive(int __chid, void *__msg, _Sizet __bytes, struct _msg_info *__info) */
        // pub fn MsgReceive(chid: c_int, msg: *mut Pulse, msglen: usize, info: *mut c_void) -> c_int;
        // pub fn sleep(seconds: u32) -> u32; // Define the sleep function
        // // Define the ConnectAttach function
        // pub fn ConnectAttach(nd: u32, pid: i32, chid: i32, index: u32, flags: i32) -> i32;

        // // Define the MsgSendPulse function
        // pub fn MsgSendPulse(coid: c_int, priority: c_int, code: c_int, value: c_int) -> c_int;

        // pub fn pthread_create(
        //     thread: *mut PthreadT,
        //     attr: *const PthreadAttrT,
        //     start_routine: extern "C" fn(*mut c_void) -> *mut c_void,
        //     arg: *mut c_void,
        // ) -> PthreadCreateResult;

        // Define other necessary pthread functions as needed
        // pub fn pthread_join(thread: PthreadT, retval: *mut *mut c_void) -> c_int;
        // pub fn pthread_exit(retval: *mut c_void) -> !;

        // pub fn out32(__port: u16, __value: u32);
        //_Uintptrt mmap_device_io(size_t __len, _Uint64t __io);
        pub fn mmap_device_io(__len: usize, __io: u64) -> usize;

        // pub fn InterruptAttachEvent(__intr: c_int, __event: *const sigevent, __flags: c_uint) -> c_int;

        pub fn name_attach(dpp: *mut dispatch_t, path: *const c_char, flags: c_uint) -> *mut name_attach_t;
        pub fn name_detach(attach: *mut name_attach_t, flags: c_uint)-> c_int;

        pub fn name_open(name: *const c_char, flags: c_uint) -> c_int;
        pub fn name_close(fd: c_int) -> c_int;
    }

}

pub fn channel_create(flags: u32) -> i32 {
    unsafe { ChannelCreate(flags as c_uint) }
}

pub fn channel_destroy(chid: i32) -> i32 {
    unsafe { ChannelDestroy(chid as c_int) }
}

pub fn connect_attach(nd: u32, pid: libc::pid_t, chid: i32, index: u32, flags: i32) -> i32 {
    unsafe {
        libc::ConnectAttach(
            nd as c_uint,
            pid,
            chid as c_int,
            index as c_uint,
            flags as c_int,
        )
    }
}

pub fn connect_detach(chid: i32) -> i32 {
    unsafe {
        libc::ConnectDetach(
            chid as c_int,
        )
    }
}

pub fn name_attach(dpp:Option<*mut dispatch_t>, path: &str, flags: u32) -> Option<&name_attach_t> {
        let c_str_path = CString::new(path).expect("Path contained internal null byte");
        let ptr: *const c_char = c_str_path.as_ptr();
        unsafe {
            let c_attach = qnxffi::name_attach(dpp.unwrap_or(ptr::null_mut()),ptr , flags);
            c_attach.as_ref()
        }
}

pub fn name_detach(attach: *mut name_attach_t, flags: u32) -> c_int {
    unsafe {
        qnxffi::name_detach(attach, flags)
    }
}

pub fn name_open(path: &str, flags: u32) -> c_int {
    unsafe {
        let c_str_path = CString::new(path).expect("Path contained internal null byte");
        let ptr: *const c_char = c_str_path.as_ptr();
        qnxffi::name_open(ptr , flags)
    }
}

pub fn name_close(fd: c_int) -> c_int {
    unsafe {
        qnxffi::name_close(fd)
    }
}

pub fn msg_send_pulse(coid: i32, priority: i32, code : i32, value: i32) -> i32 {
    unsafe {
        libc::MsgSendPulse(
            coid as c_int,
            priority as c_int,
            code as c_int,
            value as c_int,
        )
    }
}
pub fn msg_receive(chid: i32, msg: &mut MsgHeader, info: Option<&mut libc::_msg_info64>) -> i32 {
    unsafe {
        let bytes = std::mem::size_of::<MsgHeader>();
        let msg_info = match info {
            Some(x) => {x},
            None => {::core::ptr::null_mut()}
        };

        libc::MsgReceive(
            chid as c_int,
            msg as *const _ as *mut c_void,
            bytes,
            msg_info
        )
    }
}

pub fn msg_receive_pulse(chid: i32, msg: &mut MsgHeader, info: Option<&mut libc::_msg_info64>) -> i32 {
    unsafe {
        let bytes = std::mem::size_of::<MsgHeader>();
        let msg_info = match info {
            Some(x) => {x},
            None => {::core::ptr::null_mut()}
        };

        libc::MsgReceivePulse(
            chid as c_int,
            msg as *const _ as *mut c_void,
            bytes,
            msg_info
        )
    }
}



// pub fn msg_send(coid: i32, msg: MsgInfo, ){
//     unsafe {
//         MsgSend(
//             __coid as c_int,
//             __smsg as *const c_void,
//             __sbytes as usize,
//             __rmsg as *mut c_void,
//             __rbytes as usize,
//         )
//     }
// }

// #[inline(always)]
// pub unsafe fn out32(port: u16, value: u32) {
//     let mut p = port;
//     let mut v = value;
//     unsafe {
//         asm!(
//             "outl {p}, {v}",
//             p = in(reg) p,   // Use "dx" for the port
//             v = in(reg) v, // Use "eax" for the value
//             // inout("dx") port => _,   // Use "dx" for the port
//             // inout("eax") value => _, // Use "eax" for the value

//             options(nomem, nostack) // Options to prevent memory and stack usage
//         );
//     }
// }

pub fn thread_ctrl(cmd: i32, data: Option<*mut c_void> ) {
unsafe {
        libc::ThreadCtl(cmd, data.unwrap_or_default());
    }
}

unsafe extern "C" {
    fn InterruptEnable();
}

pub fn interrupt_enable() {
    // Inline assembly to enable interrupts and execute a NOP
    // #[cfg(target_arch = "x86_64")]
    // unsafe {
    //     asm!(
    //         "sti", // Enable interrupts
    //         "nop", // No operation
    //         options(nomem) // Indicate that this code does not read or write memory
    //     );
    // }
    // #[cfg(target_arch = "arm")]
    unsafe {InterruptEnable();}
}


pub fn interrupt_attach_event(intr: i32,
    event: *const libc::sigevent,
    flags: u32,
) -> i32 {
    unsafe {
        libc::InterruptAttachEvent(
            intr as std::os::raw::c_int,
            event,
            flags as std::os::raw::c_uint,
        )
    }
}


pub fn interrupt_attach<T>(
    intr: i32,
    handler: unsafe extern "C" fn(__area: *mut c_void, __id: c_int) -> *const crate::sigevent,
    com_area: Option<&mut T>,
    flags: u32,
) -> i32 {
    // We Box the closure to give it a stable address on the heap.
    // This is critical because InterruptAttach is persistent;
    // the pointer must remain valid after this function returns.
    // let boxed_handler = Box::new(handler);
    // let handler_ptr = Box::into_raw(handler);

    let (area_ptr,area_size) = match com_area {
    Some(data) => (
            data as *mut T as *mut c_void, 
            std::mem::size_of::<T>() as c_int  // Get size of the struct/type
        ),
        None => (ptr::null_mut(), 0),
    };

    unsafe {
        libc::InterruptAttach(
            intr as c_int,
            Some(handler),
            area_ptr,
            area_size, // size is usually 0 for standard handlers
            flags as c_uint,
        )

       
    }
}

pub fn interrupt_unmask(intr: c_int,
    id: c_int
) -> c_int {
     unsafe {libc::InterruptUnmask(intr, id)}
}

pub fn interrupt_mask(intr: c_int,
    id: c_int
) -> c_int {
     unsafe {libc::InterruptMask(intr, id)}
}

pub fn out32(port: u16, value: u32) {
    unsafe {
        asm!(
            // "outl {:value}, {port}",
            "out dx, eax",
            in("eax") value,
            in("dx") port,
            options(nostack, nomem)
        );
    }
}




macro_rules! bulk_reexport {
    ($($name:ident),*) => {
        $(
            pub use libc::$name;
        )*
    };
}


pub mod qnx_consts {
bulk_reexport!(
    _NTO_SIDE_CHANNEL,
    _NTO_TCTL_IO
    
);


pub const SIGEV_PULSE_PRIO_INHERIT: i32 = -1;
}


