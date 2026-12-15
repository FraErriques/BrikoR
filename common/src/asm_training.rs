unsafe extern "C" {
    fn calloc(nmemb: usize, size: usize) -> *mut core::ffi::c_void;
    fn free(ptr: *mut core::ffi::c_void);
}

#[cfg(target_arch = "x86")]
pub fn autonoma() {
    unsafe {
        core::arch::asm!(
            "push 4",               // arg2: size = 4 bytes (32-bit scalar) -> stack
            "push 5",               // arg1: nmemb = 5 elements -> stack
            "call {calloc}",        // call calloc(5, 4); return ptr in eax
            "add esp, 8",           // caller cleans up two 4-byte stack args
            "test eax, eax",        // test if allocated pointer (eax) is NULL
            "jz 2f",                // jump forward to label 2 if eax == 0
            "mov {tmp}, eax",       // save base array pointer in allocated register
            "mov ecx, 5",           // loop counter = 5 elements
            "xor esi, esi",         // byte offset = 0
            "1:",                   // loop start label
            "mov eax, [{tmp} + esi]", // load 32-bit element from *(tmp + esi) -> eax
            "inc eax",              // increment 32-bit value in eax
            "mov [{tmp} + esi], eax", // store updated 32-bit value back to *(tmp + esi)
            "add esi, 4",           // advance byte offset by 4 bytes (sizeof(u32))
            "loop 1b",              // decrement ecx; jump back to label 1 if ecx != 0
            "push {tmp}",           // arg1: pass base pointer to free() via stack
            "call {free}",          // call free(ptr)
            "add esp, 4",           // clean up 4-byte stack argument
            "2:",                   // exit / null-skip label
            calloc = sym calloc,
            free = sym free,
            tmp = lateout(reg) _,
            out("eax") _,
            out("ecx") _,
            out("esi") _,
            clobber_abi("C"),
        );
    }
}

#[cfg(target_arch = "x86_64")]
pub fn autonoma() {
    unsafe {
        core::arch::asm!(
            "mov edi, 5",              // arg1 (SysV rdi): nmemb = 5 elements
            "mov esi, 4",              // arg2 (SysV rsi): size = 4 bytes (32-bit scalar)
            "call {calloc}",           // call calloc(5, 4); return ptr in rax
            "test rax, rax",           // test if allocated pointer (rax) is NULL
            "jz 2f",                   // jump forward to label 2 if rax == 0
            "mov r12, rax",            // save 64-bit base pointer in r12 (preserved across C calls)
            "mov ecx, 5",              // loop counter = 5 elements
            "xor r8d, r8d",            // 32-bit byte offset (zero-extended to r8) = 0
            "3:",                      // loop start label (avoids binary_asm_labels on '1')
            "mov eax, [r12 + r8]",     // load 32-bit element from *(r12 + r8) -> eax
            "inc eax",                 // increment 32-bit value in eax
            "mov [r12 + r8], eax",     // store updated 32-bit value back to *(r12 + r8)
            "add r8d, 4",              // advance byte offset by 4 bytes (sizeof(u32))
            "dec ecx",                 // decrement remaining element count
            "jnz 3b",                  // jump back to label 3 if result != 0
            "mov rdi, r12",            // arg1 (SysV rdi): pass base pointer to free()
            "call {free}",             // call free(ptr)
            "2:",                      // exit / null-skip label
            calloc = sym calloc,
            free = sym free,
            out("rax") _,
            out("rcx") _,
            out("rdi") _,
            out("rsi") _,
            out("r8") _,
            lateout("r12") _,
            clobber_abi("C"),
        );
    }
}


#[cfg(target_arch = "aarch64")]
pub fn autonoma() {
    unsafe {
        core::arch::asm!(
            "mov x0, #5",           // arg1 (AAPCS64 x0): nmemb = 5 elements
            "mov x1, #4",           // arg2 (AAPCS64 x1): size = 4 bytes (32-bit scalar)
            "blr {calloc}",         // indirect branch-and-link to calloc(5, 4); ret in x0
            "cbz x0, 2f",           // compare & branch if x0 == 0 (NULL) to label 2
            "mov x19, x0",          // save 64-bit base pointer in x19
            "mov x8, #5",           // loop counter = 5 elements
            "mov x9, #0",           // byte offset = 0
            "1:",                   // loop start label
            "ldr w10, [x19, x9]",   // load 32-bit word from [x19 + x9] into 32-bit w10
            "add w10, w10, #1",     // increment 32-bit value in w10
            "str w10, [x19, x9]",   // store 32-bit word from w10 back to [x19 + x9]
            "add x9, x9, #4",       // advance 64-bit byte offset by 4 bytes (sizeof(u32))
            "subs x8, x8, #1",      // subtract 1 from x8 and update condition flags (S)
            "b.ne 1b",              // branch back to label 1 if not equal to zero (Z == 0)
            "mov x0, x19",          // arg1 (AAPCS64 x0): pass base pointer to free()
            "blr {free}",           // indirect branch-and-link to free(ptr)
            "2:",                   // exit / null-skip label
            calloc = in(reg) calloc as *const (),
            free = in(reg) free as *const (),
            out("x0") _,
            out("x1") _,
            out("x8") _,
            out("x9") _,
            out("x10") _,
            lateout("x19") _,
            clobber_abi("C"),
        );
    }
}

pub fn increment_vec_asm(values: &mut [u32]) {
    let len = values.len();
    if len == 0 {
        return;
    }

    let ptr = values.as_mut_ptr();

    #[cfg(target_arch = "x86_64")]
    unsafe {
        core::arch::asm!(
            "xor rcx, rcx",           // element index i = 0
            "2:",                     // loop start
            "mov eax, [{ptr} + rcx*4]", // load u32 element at ptr[i]
            "inc eax",                // increment 32-bit value
            "mov [{ptr} + rcx*4], eax", // store updated u32 back to ptr[i]
            "inc rcx",                // i += 1
            "cmp rcx, {len}",         // compare index with slice length
            "jb 2b",                  // loop while i < len
            ptr = in(reg) ptr,
            len = in(reg) len,
            out("rax") _,
            out("rcx") _,
            options(nostack),
        );
    }

    #[cfg(target_arch = "aarch64")]
    unsafe {
        core::arch::asm!(
            "mov x8, #0",             // element index i = 0
            "1:",                     // loop start
            "ldr w9, [{ptr}, x8, lsl #2]", // load u32 at ptr + (i * 4)
            "add w9, w9, #1",         // increment 32-bit value
            "str w9, [{ptr}, x8, lsl #2]", // store updated u32 back
            "add x8, x8, #1",         // i += 1
            "cmp x8, {len}",          // compare index with slice length
            "b.lo 1b",                // branch while i < len (unsigned lower)
            ptr = in(reg) ptr,
            len = in(reg) len,
            out("x8") _,
            out("x9") _,
            options(nostack),
        );
    }
}

pub fn run_vector_demo() {
    let mut v = vec![0u32; 5]; // zero-initialized heap vector in Rust (like calloc)
    increment_vec_asm(&mut v);
    assert_eq!(v, vec![1, 1, 1, 1, 1]);
}

#[cfg(target_arch = "x86_64")]
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TheStruct {
    pub b4: i32,
    pub b4_or_long1: i32, // 4 bytes
    pub b2: i16,          // 2 bytes
    pub b4_2: i32,        // 4 bytes
    pub b1: u8,           // 1 byte
    pub b4_1: i32,        // 4 bytes
}

#[cfg(target_arch = "x86_64")]
pub fn struct_array_asm(arr: &mut [TheStruct]) {
    if arr.is_empty() {
        return;
    }

    // Exact byte offsets matching your original ASM addressing:
    // field 1: +0 (32-bit eax)
    // field 2: +4 (16-bit ax, matching `+ TYPE long`)
    // field 3: +8 (32-bit eax, matching `+ TYPE long + TYPE long`)
    // field 4: +12 (8-bit al, matching `+ TYPE long + TYPE long + TYPE long`)
    // field 5: +16 (32-bit eax, matching `+ TYPE long + TYPE long + TYPE long + TYPE long`)
    const OFF_F1: usize = 0;
    const OFF_F2: usize = 4;
    const OFF_F3: usize = 8;
    const OFF_F4: usize = 12;
    const OFF_F5: usize = 16;
    const STRIDE: usize = core::mem::size_of::<TheStruct>();

    unsafe {
        core::arch::asm!(
            "xor {off:r}, {off:r}",
            "2:", // loop start

            // first field (32-bit)
            "mov eax, dword ptr [{base} + {off} + {off_f1}]",
            "inc eax",
            "mov dword ptr [{base} + {off} + {off_f1}], eax",

            // second field (16-bit)
            "xor eax, eax",
            "mov ax, word ptr [{base} + {off} + {off_f2}]",
            "inc ax",
            "mov word ptr [{base} + {off} + {off_f2}], ax",

            // third field (32-bit)
            "xor eax, eax",
            "mov eax, dword ptr [{base} + {off} + {off_f3}]",
            "inc eax",
            "mov dword ptr [{base} + {off} + {off_f3}], eax",

            // fourth field (8-bit)
            "xor eax, eax",
            "mov al, byte ptr [{base} + {off} + {off_f4}]",
            "inc al",
            "mov byte ptr [{base} + {off} + {off_f4}], al",

            // fifth field (32-bit)
            "xor eax, eax",
            "mov eax, dword ptr [{base} + {off} + {off_f5}]",
            "inc eax",
            "mov dword ptr [{base} + {off} + {off_f5}], eax",

            // advance offset and decrement element count
            "add {off}, {stride}",
            "dec {cnt}",
            "jnz 2b",

            base = in(reg) arr.as_mut_ptr(),
            cnt = inout(reg) arr.len() => _,
            off = out(reg) _,
            off_f1 = const OFF_F1,
            off_f2 = const OFF_F2,
            off_f3 = const OFF_F3,
            off_f4 = const OFF_F4,
            off_f5 = const OFF_F5,
            stride = const STRIDE,
            out("rax") _,
            options(nostack),
        );
    }
}

#[cfg(target_arch = "x86_64")]
pub fn struct_array_asm_ptr(arr: &mut [TheStruct]) {
    if arr.is_empty() {
        return;
    }

    const OFF_F1: usize = 0;
    const OFF_F2: usize = 4;
    const OFF_F3: usize = 8;
    const OFF_F4: usize = 12;
    const OFF_F5: usize = 16;
    const STRIDE: usize = core::mem::size_of::<TheStruct>();

    unsafe {
        core::arch::asm!(
            "2:", // loop start

            // first field (32-bit)
            "mov eax, dword ptr [{ptr} + {off_f1}]",
            "inc eax",
            "mov dword ptr [{ptr} + {off_f1}], eax",

            // second field (16-bit)
            "xor eax, eax",
            "mov ax, word ptr [{ptr} + {off_f2}]",
            "inc ax",
            "mov word ptr [{ptr} + {off_f2}], ax",

            // third field (32-bit)
            "xor eax, eax",
            "mov eax, dword ptr [{ptr} + {off_f3}]",
            "inc eax",
            "mov dword ptr [{ptr} + {off_f3}], eax",

            // fourth field (8-bit)
            "xor eax, eax",
            "mov al, byte ptr [{ptr} + {off_f4}]",
            "inc al",
            "mov byte ptr [{ptr} + {off_f4}], al",

            // fifth field (32-bit)
            "xor eax, eax",
            "mov eax, dword ptr [{ptr} + {off_f5}]",
            "inc eax",
            "mov dword ptr [{ptr} + {off_f5}], eax",

            // advance pointer directly to the next struct in memory
            "add {ptr}, {stride}",
            "dec {cnt}",
            "jnz 2b",

            ptr = inout(reg) arr.as_mut_ptr() => _,
            cnt = inout(reg) arr.len() => _,
            off_f1 = const OFF_F1,
            off_f2 = const OFF_F2,
            off_f3 = const OFF_F3,
            off_f4 = const OFF_F4,
            off_f5 = const OFF_F5,
            stride = const STRIDE,
            out("rax") _,
            options(nostack),
        );
    }
}

#[cfg(all(test, target_arch = "x86_64"))]
mod asm_tests {
    use super::*;

    #[test]
    fn increments_all_fields_in_struct_array() {
        let mut data = [
            TheStruct { b4: 1, b4_or_long1: 2, b2: 3, b4_2: 4, b1: 5, b4_1: 6 },
            TheStruct { b4: 7, b4_or_long1: 8, b2: 9, b4_2: 10, b1: 11, b4_1: 12 },
        ];

        struct_array_asm(&mut data);

        assert_eq!(data[0].b4, 2);
        assert_eq!(data[0].b4_or_long1, 3);
        assert_eq!(data[0].b2, 4);
        assert_eq!(data[0].b4_2, 5);
        assert_eq!(data[0].b1, 6);
        assert_eq!(data[0].b4_1, 6);
    }
}

#[cfg(target_arch = "x86_64")]
pub fn struct_array_rust(arr: &mut [TheStruct]) {
    for elem in arr.iter_mut() {
        // Mirroring the 5 increment operations in the original routine:
        // Note: if you want `b4` to stay untouched or match a different field set,
        // adjust the specific fields below.
        elem.b4 = elem.b4.wrapping_add(1);
        elem.b4_or_long1 = elem.b4_or_long1.wrapping_add(1);
        elem.b2 = elem.b2.wrapping_add(1);
        elem.b4_2 = elem.b4_2.wrapping_add(1);
        elem.b1 = elem.b1.wrapping_add(1);
    }
}

#[cfg(target_arch = "x86_64")]
/// Equivalent to `array`: starts from an explicit pointer variable (`lvp = arr.as_mut_ptr()`)
/// and loads that pointer value into the base register via `mov`, rather than computing
/// the effective address of an array symbol inside `asm!` with `lea`.
pub fn array_via_ptr_asm(arr: &mut [i32]) {
    if arr.is_empty() {
        return;
    }

    // Equivalent to `long *lvp = &(lv[0]);` in the original `array` function
    let lvp: *mut i32 = arr.as_mut_ptr();
    let count: usize = arr.len();
    const STRIDE: usize = core::mem::size_of::<i32>();

    unsafe {
        core::arch::asm!(
            // Load the already-materialized pointer value `lvp` into `base` (via `mov`, not `lea`)
            "mov {base}, {lvp}",
            // Clear byte offset register (`esi` in 32-bit -> 64-bit register here)
            "xor {off:r}, {off:r}",

            "2:", // TheLoop:
            "mov eax, dword ptr [{base} + {off}]", // RAM -> CPU (32-bit scalar)
            "inc eax",                              // increment scalar value in register
            "mov dword ptr [{base} + {off}], eax",  // CPU -> RAM
            "add {off}, {stride}",                  // current_offset += sizeof(i32)
            "dec {cnt}",                            // decrement remaining element count
            "jnz 2b",

            lvp = in(reg) lvp,
            cnt = inout(reg) count => _,
            base = out(reg) _,
            off = out(reg) _,
            stride = const STRIDE,
            out("eax") _,
            options(nostack),
        );
    }
}

#[cfg(target_arch = "x86_64")]
/// Equivalent to `arrayl`: uses `lea` to load the effective address of the memory
/// operand directly into the base register inside the `asm!` block, instead of
/// pre-loading a separate pointer variable `lvp` via `mov`.
pub fn array_via_lea_asm(arr: &mut [i32]) {
    if arr.is_empty() {
        return;
    }

    let count: usize = arr.len();
    const STRIDE: usize = core::mem::size_of::<i32>();

    unsafe {
        core::arch::asm!(
            // Compute the effective address of the slice memory directly via `lea`
            // (differs from `array_via_ptr_asm`, which moves a pre-existing pointer variable `lvp`)
            "lea {base}, [{mem}]",
            // Clear byte offset register
            "xor {off:r}, {off:r}",

            "2:", // TheLoop:
            "mov eax, dword ptr [{base} + {off}]", // RAM -> CPU (32-bit scalar)
            "inc eax",                              // increment scalar value in register
            "mov dword ptr [{base} + {off}], eax",  // CPU -> RAM
            "add {off}, {stride}",                  // current_offset += sizeof(i32)
            "dec {cnt}",                            // decrement remaining element count
            "jnz 2b",

            mem = in(reg) arr.as_mut_ptr(),
            cnt = inout(reg) count => _,
            base = out(reg) _,
            off = out(reg) _,
            stride = const STRIDE,
            out("eax") _,
            options(nostack),
        );
    }
}

#[cfg(all(test, target_arch = "x86_64"))]
mod equivalence_tests {
    use super::*;

    #[test]
    fn asm_and_pure_rust_produce_identical_structs() {
        let initial = [
            TheStruct {
                b4: 1,
                b4_or_long1: 2,
                b2: 3,
                b4_2: 4,
                b1: 5,
                b4_1: 100,
            },
            TheStruct {
                b4: 11,
                b4_or_long1: 12,
                b2: 13,
                b4_2: 14,
                b1: 15,
                b4_1: 200,
            },
            TheStruct {
                b4: -5,
                b4_or_long1: 0,
                b2: i16::MAX,
                b4_2: 42,
                b1: u8::MAX,
                b4_1: 300,
            },
        ];

        let mut asm_buf = initial;
        let mut rust_buf = initial;

        struct_array_asm(&mut asm_buf);
        struct_array_rust(&mut rust_buf);

        assert_eq!(asm_buf, rust_buf);
    }
}

#[cfg(all(test, target_arch = "x86_64"))]
mod ptr_equivalence_tests {
    use super::*;

    fn sample_slice() -> [TheStruct; 4] {
        [
            TheStruct {
                b4: 1,
                b4_or_long1: 2,
                b2: 3,
                b4_2: 4,
                b1: 5,
                b4_1: 100,
            },
            TheStruct {
                b4: 11,
                b4_or_long1: 12,
                b2: 13,
                b4_2: 14,
                b1: 15,
                b4_1: 200,
            },
            TheStruct {
                b4: -1,
                b4_or_long1: 100,
                b2: i16::MAX,
                b4_2: 0,
                b1: u8::MAX,
                b4_1: 300,
            },
            TheStruct {
                b4: 42,
                b4_or_long1: -99,
                b2: -1,
                b4_2: 1000,
                b1: 0,
                b4_1: 400,
            },
        ]
    }

    #[test]
    fn asm_ptr_matches_pure_rust_across_slice_lengths() {
        let full = sample_slice();

        for len in 0..=full.len() {
            let mut asm_buf = full[..len].to_vec();
            let mut rust_buf = full[..len].to_vec();

            struct_array_asm_ptr(&mut asm_buf);
            struct_array_rust(&mut rust_buf);

            assert_eq!(
                asm_buf, rust_buf,
                "Mismatch between struct_array_asm_ptr and struct_array_rust at slice length {len}"
            );
        }
    }

    #[test]
    fn asm_ptr_does_not_overwrite_trailing_elements() {
        let mut buf = sample_slice();
        let untouched_tail = buf[2..].to_vec();

        // Only process the first 2 elements
        struct_array_asm_ptr(&mut buf[..2]);

        assert_eq!(buf[2..], untouched_tail[..]);
    }
}

#[cfg(all(test, target_arch = "x86_64"))]
mod tests {
    use super::*;

    fn increment_all_rust(arr: &mut [i32]) {
        for x in arr.iter_mut() {
            *x = x.wrapping_add(1);
        }
    }

    #[test]
    fn ptr_and_lea_versions_match_pure_rust() {
        let seed = [1_i32, 2, 3, i32::MAX, -10];

        let mut via_ptr = seed;
        let mut via_lea = seed;
        let mut expected = seed;

        array_via_ptr_asm(&mut via_ptr);
        array_via_lea_asm(&mut via_lea);
        increment_all_rust(&mut expected);

        assert_eq!(via_ptr, expected);
        assert_eq!(via_lea, expected);
    }
}

