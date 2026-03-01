use core::panic;
use std::fs::File;
use std::io::ErrorKind;

fn main() {
    let greeting_file = File::open("hello.txt").unwrap_or_else(|error| {
        if error.kind() == ErrorKind::NotFound {
            File::create("hello.txt").unwrap_or_else(|error| {
                panic!("File creation failed: {error:?} ");
            })
        } else {
            panic!("Error opening file: {error:?} ");
        }
    });
    
    // let greeting_file_2 = File::open("hello2.txt").unwrap(); // this will panic if file does not exist
    
    let greeting_file_2 = File::open("hello2.txt").expect("File not found");
    
    
    
}
