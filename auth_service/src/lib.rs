#![allow(dead_code, unused_variables)]

mod database {
    pub enum Status {
        Connected,
        Interrupted,
    }

    pub fn connect_to_db() -> Status {
        Status::Connected
    }

    pub fn get_user() {}
}

pub mod auth_util {
    pub fn login(cred: models::Credentials) {
        super::database::get_user();
    }

    pub mod models {
        pub struct Credentials {
            pub username: String,
            pub password: String,
        }
    }
}

pub fn authenticate(cred: auth_util::models::Credentials) {
    if let database::Status::Connected = database::connect_to_db() {
        auth_util::login(cred);
        println!("authenticated");
    }
}
