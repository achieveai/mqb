use chrono::{DateTime, Utc};
use mqb_core::kp::KeyPathableAsRoot;
use mqb_macro::KeyPathable;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, KeyPathable)]
pub struct Person {
    #[serde(skip)]
    pub random: i32,

    #[serde(with = "chrono_dt_utc_as_dummy_string")]
    pub created: DateTime<Utc>,
}

fn invalid_dt() {
    let update = mqb_core::UpdateBuilder::new()
        .current_date(Person::kp().created())
        .try_build();
}

fn main() {}

pub mod chrono_dt_utc_as_dummy_string {
    use chrono::{DateTime, Utc};
    use serde::{Deserializer, Serialize, Serializer};

    pub fn deserialize<'de, D>(_deserializer: D) -> Result<DateTime<Utc>, D::Error>
    where
        D: Deserializer<'de>,
    {
        Ok(Utc::now())
    }

    /// Serializes an ObjectId as a hex string.
    pub fn serialize<S: Serializer>(
        val: &DateTime<Utc>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        val.to_string().serialize(serializer)
    }
}

