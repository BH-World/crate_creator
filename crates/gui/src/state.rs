use cc_core::ir::CrateGraph;
use std::sync::Mutex;

pub struct AppState {
    pub graph: Mutex<Option<CrateGraph>>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            graph: Mutex::new(None),
        }
    }
}
