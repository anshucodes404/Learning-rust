fn main() {
    // let mut x = String::from("Hello");
    // x.push_str("world"); //because it is string we can grow or shrink the size and mutate also
    // let s1 = String::from("World");
    // let s2 = s1;
    // println!("S1 is {s2}"); //borrow of moved value: s1
    // value borrowed here after move (rustc E0382
    
    // println!("string: {x}");
    // 
    
    let mut s = String::from("Anshu Kumar");
    let mut_len = mutable(&mut s);
    let (s, length) = calc_len(s); //passing the ownership
    let len = calc_len_reference(&s); //passing the reference not ownership
    println!("length of {s} is {length} ");
    println!("length of {s} is {len} ");
    println!("length of {s} is {mut_len} ")
}

fn calc_len(s: String) -> (String, usize){ //taking the ownership and then again returning it
    let len = s.len();
    (s, len)
}

fn calc_len_reference(s: &String) -> usize{ //refactored one don't take ownership only reference
    let len = s.len();
    len
}

fn mutable(s: &mut String) -> usize{
    s.push_str("Manash");
    s.len()
}