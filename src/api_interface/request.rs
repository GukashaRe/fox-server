use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Default)]
pub struct AddQQBlackListSingle {
    pub user_id: i64,
    pub access_token: String,
}
