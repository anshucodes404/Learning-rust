struct User {
    active: bool,
    username: String,
    email: String,
    sign_in_count: u64,
}


fn main(){
    // let mut user_1 = User { //order doesn't matter
    //     email: String::from("anshukr95086@gmail.com"),
    //     username: String::from("anshucodes404"),
    //     active: true,
    //     sign_in_count: 45
    // };

    let user_1 = build_user(String::from("anshu"), String::from("abc@gmail.com"));

    // let user_2 = User {
    //     active: user1.active, // here the ownership will also be changed
    //     username: user1.username,
    //     email: String::from("another@example.com"),
    //     sign_in_count: user1.sign_in_count,
    // }

    //instead of copying every fields we can specially change the required one and rest spread others

    let user_2 = User {
        email: String::from("kjsdhi@gmail.com"),
        ..user_1
    };

    let user_1 = user_2;

    println!("The user name is {}", user_1.username);

    // user_1.username = String::from("Something else");

    println!("The user name is {}", user_1.username);
}

fn build_user (username: String, email: String) -> User {
    User{
        username,
        email: email,
        active: true,
        sign_in_count: 0
    }
}