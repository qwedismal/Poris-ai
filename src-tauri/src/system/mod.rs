use serde::Serialize;

#[derive(Serialize, Debug, Clone)]
pub struct SystemInfoData {
    pub hostname: String,
    pub username: String,
}

pub struct SystemInfo;
impl SystemInfo {
    pub fn new() -> Self { Self }
}
