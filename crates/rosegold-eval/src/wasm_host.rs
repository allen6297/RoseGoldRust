//! Clock imported from the browser host.

#[link(wasm_import_module = "env")]
extern "C" {
    fn rg_now_ms() -> f64;
}

pub fn now_ms() -> i64 {
    unsafe { rg_now_ms() as i64 }
}
