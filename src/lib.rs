// SPDX-License-Identifier: MIT
// Author:  Giovanni Santini
// Mail:    giovanni.santini@proton.me
// Github:  @San7o

//! Safe bindings for `libhello`

//
// Bring the bindings into scope
//

mod bindings;

// Export the raw (unsafe) bindings
// pub use crate::bindings::*;

//
// Export safe wrappers
//

use std::ffi::CStr;
use std::os::raw::c_char;

#[derive(Debug)]
pub struct HelloStruct {
    pub x: i32,
    pub y: char,
    pub message: String,
}

/// Prints a greet message and fills `hss` with some fancy values.
pub fn hello_message(hss: &mut HelloStruct, a: i32, b: char)
{
    let mut hs = bindings::HelloStruct{
        x: a,
        y: b as i8,
        message: std::ptr::null_mut(),
    };
    
    unsafe {
        bindings::hello_message(&mut hs, a, b as i8);
        hss.x = hs.x;
        hss.y = (hs.y as u8) as char;
        hss.message = CStr::from_ptr(hs.message as *const c_char)
            .to_string_lossy().to_string();
    }
}
