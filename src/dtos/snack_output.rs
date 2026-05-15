use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SnackOutputDto {
    pub id: i32,
    pub name: String,
    pub stype: String,
    pub price: f64
}
