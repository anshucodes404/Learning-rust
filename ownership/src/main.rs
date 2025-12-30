fn main() {
    let mut x = String::from("Hello");
    x.push_str("world"); //because it is string we can grow or shrink the size and mutate also
    let s1 = String::from("World");
    let s2 = s1;
    println!("S1 is {s1}"); //borrow of moved value: s1
    // value borrowed here after move (rustc E0382
    
    println!("string: {x}");
}
