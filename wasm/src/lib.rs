//! Numbered WebAssembly calls for physics counting statistics.
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bad_calls_clear_results() {
        for function in [0, 30, u32::MAX] {
            assert_eq!(rm_physstats_wasm_args(0), STATE.with(|s| address(s.borrow().args.as_ptr())));
            assert_eq!(rm_physstats_wasm_call(function), RM_PHYSSTATS_WASM_BAD_CALL);
            assert_eq!(rm_physstats_wasm_result_len(), 0);
        }
    }
}
