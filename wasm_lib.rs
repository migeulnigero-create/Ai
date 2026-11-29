mod engine;

use engine::{obfuscate_luau, ObfOptions};
use std::slice;

#[no_mangle]
pub extern "C" fn wasm_alloc(size: usize) -> *mut u8 {
    let mut buf = Vec::with_capacity(size);
    let ptr = buf.as_mut_ptr();
    std::mem::forget(buf);
    ptr
}

#[no_mangle]
pub extern "C" fn wasm_dealloc(ptr: *mut u8, size: usize) {
    unsafe {
        let _ = Vec::from_raw_parts(ptr, 0, size);
    }
}

static mut LAST_OPS: usize = 0;
static mut LAST_CONSTS: usize = 0;
static mut LAST_PROTOS: usize = 0;

#[no_mangle]
pub extern "C" fn get_last_ops() -> usize { unsafe { LAST_OPS } }
#[no_mangle]
pub extern "C" fn get_last_consts() -> usize { unsafe { LAST_CONSTS } }
#[no_mangle]
pub extern "C" fn get_last_protos() -> usize { unsafe { LAST_PROTOS } }

#[no_mangle]
pub extern "C" fn obfuscate_wasm(
    src_ptr: *const u8,
    src_len: usize,
    seed: u32,
    flags: u32,
    out_ptr: *mut u8,
    out_max: usize,
) -> i32 {
    let bytes = unsafe { slice::from_raw_parts(src_ptr, src_len) };
    let src = match std::str::from_utf8(bytes) {
        Ok(s) => s,
        Err(_) => return -1,
    };

    let opts = ObfOptions {
        seed: (seed as u64) ^ 0x9E3779B97F4A7C15,
        encrypt_constants: (flags & 1) != 0,
        opaque_predicates: (flags & 2) != 0,
        anti_tamper: (flags & 4) != 0,
    };

    let result_str = match obfuscate_luau(src, opts) {
        Ok((luau, stats)) => {
            unsafe {
                LAST_OPS = stats.opcode_count;
                LAST_CONSTS = stats.const_count;
                LAST_PROTOS = stats.proto_count;
            }
            luau
        }
        Err(err) => format!("ERR:{}", err),
    };

    let out_bytes = result_str.as_bytes();
    let copy_len = out_bytes.len().min(out_max);
    unsafe {
        std::ptr::copy_nonoverlapping(out_bytes.as_ptr(), out_ptr, copy_len);
    }
    copy_len as i32
}
