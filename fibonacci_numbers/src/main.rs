use std::io;

fn main(){
    let mut first = 0;
    let mut second = 1;
    let mut result: u32 = 0;
    println!("hello");
    println!("Enter the position of fibonacci number: ");
    let mut position = String::new();
    io::stdin().read_line(&mut position).expect("Enter a number");
    
    let position: u32 = match position.trim().parse(){
        Ok(num) => num,
        Err(_) => {
            println!("Please enter a number");
            9999
        },
    };
    
    // Handle base cases for position 0 and 1
    if position == 0 {
        result = 0;
    } else if position == 1 {
        result = 1;
    } else {
        // Iterate from the 2nd position up to the desired position
        for _ in 2..=position {
            result = first + second;
            first = second;
            second = result;
        }
    }

    // Use a println! macro to display the final result
    println!("The Fibonacci number at position {} is: {}", position, result);
}
