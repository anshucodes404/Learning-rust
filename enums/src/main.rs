// #[derive(Debug)]
// enum IPAddKind{ 
//     V4,
//     V6
// }

// struct IPAddress {
//     ip: String,
//     version: IPAddKind
// }

// impl IPAddress {
//     fn new(address: &str) -> Self {
//         Self {
//             ip: address.to_string(),
//             version: IPAddKind::V4
//         }
//     }
// }
 
// fn main() {
//     println!("Hello, world!");
    
//     let google_address = IPAddress::new("73.84539.2323");

//     route(google_address);

// }   
 
// fn route(ip: IPAddress){
//     println!("This is IP address of {} of kind {:?}", ip.ip, ip.version);
// }


#[derive(Debug)]
enum IPAddKind{ 
    V4(String),
    V6(String),
}

fn main(){
    route(IPAddKind::V4(String::from("3764.3948.7346")));
}

fn route(ip: IPAddKind){
    println!("IP address is {:?} ", ip);
}