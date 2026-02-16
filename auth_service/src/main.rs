// use auth_service::Credentials;
// use auth_service::authenticate;

use auth_service::{auth_util::models::Credentials, authenticate};

fn main() {
    println!("Hello, world!");

    let cred = Credentials {
        username: String::from("Anshu"),
        password: String::from("jwheuw"),
    };

    authenticate(cred);
}
