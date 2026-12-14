use crate::config::Config;

mod config;
mod request;

fn main() {
    println!("Hello, world!");

    let config = Config::load("./config.json.example");
    println!("{:?}", config);
}
