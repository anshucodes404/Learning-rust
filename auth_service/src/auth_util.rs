pub mod models;

pub fn login(cred: models::Credentials) {
        super::database::get_user();
    }
