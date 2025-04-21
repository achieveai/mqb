use mqb_core::kp::KeyPathableAsRoot;
use mqb_macro::KeyPathable;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, KeyPathable)]
pub struct Person {
    #[serde(skip)]
    pub random: i32,
}

fn invalid_kp() {
    let kp = Person::kp().random();
}

fn main() {}
