#[cfg(debug_assertions)]
pub fn is_release() -> bool {
    false
}

#[cfg(not(debug_assertions))]
pub fn is_release() -> bool {
    true
}
