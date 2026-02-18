#![allow(dead_code, unused_variables)]

mod database;

pub mod auth_util;

use database::{Status, connect_to_db};
use auth_util::login;

pub fn authenticate(cred: auth_util::models::Credentials) {
    if let Status::Connected = connect_to_db() {
        login(cred);
        println!("authenticated");
    }
}
