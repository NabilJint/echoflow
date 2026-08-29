//! Runtime smoke test: types a known string into whatever has OS focus.
//! Only run this deliberately against a scratch target (see the crate docs).
fn main() {
    echoflow_inject::insert_text_at_cursor("echoflow-inject smoke test ok")
        .expect("injection failed");
}
