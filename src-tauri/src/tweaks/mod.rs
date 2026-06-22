use std::sync::Arc;
use parking_lot::Mutex;

pub struct TweakEngine {
    applied: Arc<Mutex<Vec<String>>>,
}
impl TweakEngine {
    pub fn new() -> Self { Self { applied: Arc::new(Mutex::new(vec![])) } }
}
