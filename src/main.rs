// SPDX-License-Identifier: MIT
// Author:  Giovanni Santini
// Mail:    giovanni.santini@proton.me
// Github:  @San7o

// Use the safe wrappers from lib.rs

fn main() {
    
    let mut hs: libhellors::HelloStruct = libhellors::HelloStruct{
        x: 0,
        y: 'a',
        message: String::new(),
    };
    libhellors::hello_message(&mut hs, 7, 'b');
    println!("[Rust] HelloStruct: {:?}", hs);
    
}
