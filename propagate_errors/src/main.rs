#![allow(unused)]
use std::io::{self, Read};
use std::error::Error;
use std::fs::File;

// fn main() {
//     let username = match read_username_from_file() {
//         Ok(username) => username,
//         Err(_) => String::from("GUEST") 
//     };
    
//     println!("Hello, {}!", username);
    
// }

// fn read_username_from_file() -> Result<String, io::Error> {
//     // let username_file_result = File::open("hello.txt");
    
//     // let mut username_file = match username_file_result {
//     //     Ok(file) => file,
//     //     Err(e) => return Err(e)
//     // };
//     // 
    
//     // prebuilt operator "?" - if result is Ok the value is returned to the expression
//     // if result is Err the error is returned to the caller
// This error points out that we’re only allowed to use the ? 
// operator in a function that returns Result, Option, or another type that implements FromResidual.
    
//     let mut username_file = File::open("hello.txt")?;
    
//     let mut username = String::new();
    
//     // match username_file.read_to_string(&mut username) {
//     //     Ok(_) => Ok(username),
//     //     Err(e) => Err(e)
//     // }
    
//     username_file.read_to_string(&mut username)?;
//     Ok(username)
    
    
//     // the shorter form 
//     // let mut username = String::new();
//     // 
//     // File::open("hello.txt")?.read_to_string(&mut username)?;
//     // Ok(username)
//     // 
//     // 
//     // The most shortest form 
//     // 
//     // fs::read_to_string("hello.txt")  // everything handled opening to string creation to reading
// }
// 
// 

// fn main() {
//     let greeting_file = File::open("hello.txt")?;
// }
// 
// 


// fn last_char_of_first_line(text: &str) -> Option<char> {
//     text.lines().next()?.chars().last()
// }

// fn main() {
//     assert_eq!(
//         last_char_of_first_line("Hello, world\nHow are you today?"),
//         Some('d')
//     );

//     assert_eq!(last_char_of_first_line(""), None);
//     assert_eq!(last_char_of_first_line("\nhi"), None);
// }
// 
// 

// for now Box<dyn Error> is any kind of error
fn main() -> Result<(), Box<dyn Error>> {
    let greeting_file = File::open("hello.txt")?;
    
    let mut username = String::new();
    
    File::open("hello.txt")?.read_to_string(&mut username)?;
    
    
    Ok(())
}

