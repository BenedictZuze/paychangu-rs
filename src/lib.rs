pub mod models;
pub mod paychangu_client;
pub mod services;
pub mod utils;

pub use models::{Payment, Payout};
pub use paychangu_client::PayChanguClient;

pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
