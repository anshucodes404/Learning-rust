fn main() {
    let mut s = String::from("hello world");
    let res = find_first_word(&s);
    println!("For {s} the result is {}", res);
    // s.clear(); 
    // println!("For {s} the result is {}", res); This will not give any error but the result will be incorrect it will still print 5
    //so insted of returning the index we can return a slice(a referrence to part of the string)
    println!("For {s} the result is {}", res); //This will cause a compile time error in the s.clear() line itself because the slice is still in use
    s.clear(); //this will work completely fine now
    // println!("For {s} the result is {}", res); //again error will come
    array_slices();
}

// fn find_first_word(inp: &str) -> &str { //also instead of &String we can use &str this will handle both String and string literals
fn find_first_word(inp: &String) -> &str {
    let s = inp.as_bytes();
    for (i, &item) in s.iter().enumerate() {
        if item == b' '{ return &inp[0..i];}
    }
    return &inp[..];
}

//array slices

fn array_slices() {
    let a = [1, 2, 3, 4, 5];
    let slice = &a[1..3]; //this is a slice of the array a from index 1 to index 3 (excluding 3)
    assert_eq!(slice, &[2, 3]);
}
