use std::time::{SystemTime, UNIX_EPOCH};

use uuid::{Builder, Uuid};

pub fn random_uuid() -> Uuid {
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64;
    let random_tail: [u8; 10] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
    let uuid = Builder::from_unix_timestamp_millis(millis, &random_tail).into_uuid();

    uuid
}
