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
            "mov ebx, eax",         // save base array pointer in ebx
            "mov ecx, 5",           // loop counter = 5 elements
            "xor esi, esi",         // byte offset = 0
            "1:",                   // loop start label
            "mov eax, [ebx + esi]", // load 32-bit element from *(ebx + esi) -> eax
            "inc eax",              // increment 32-bit value in eax
            "mov [ebx + esi], eax", // store updated 32-bit value back to *(ebx + esi)
            "add esi, 4",           // advance byte offset by 4 bytes (sizeof(u32))
            "loop 1b",              // decrement ecx; jump back to label 1 if ecx != 0
            "push ebx",             // arg1: pass base pointer to free() via stack
            "call {free}",          // call free(ptr)
            "add esp, 4",           // clean up 4-byte stack argument
            "2:",                   // exit / null-skip label
            calloc = sym calloc,
            free = sym free,
            out("eax") _,
            out("ecx") _,
            out("esi") _,
            lateout("ebx") _,
            clobber_abi("C"),
        );
    }
}

#[cfg(target_arch = "x86_64")]
pub fn autonoma() {
    unsafe {
        core::arch::asm!(
            "mov edi, 5",           // arg1 (SysV rdi): nmemb = 5 elements
            "mov esi, 4",           // arg2 (SysV rsi): size = 4 bytes (32-bit scalar)
            "call {calloc}",        // call calloc(5, 4); return ptr in rax
            "test rax, rax",        // test if allocated pointer (rax) is NULL
            "jz 2f",                // jump forward to label 2 if rax == 0
            "mov rbx, rax",         // save 64-bit base pointer in rbx
            "mov ecx, 5",           // loop counter = 5 elements
            "xor r8d, r8d",         // 32-bit byte offset (zero-extended to r8) = 0
            "1:",                   // loop start label
            "mov eax, [rbx + r8]",  // load 32-bit element from *(rbx + r8) -> eax
            "inc eax",              // increment 32-bit value in eax
            "mov [rbx + r8], eax",  // store updated 32-bit value back to *(rbx + r8)
            "add r8d, 4",           // advance byte offset by 4 bytes (sizeof(u32))
            "dec ecx",              // decrement remaining element count
            "jnz 1b",               // jump back to label 1 if result != 0
            "mov rdi, rbx",         // arg1 (SysV rdi): pass base pointer to free()
            "call {free}",          // call free(ptr)
            "2:",                   // exit / null-skip label
            calloc = sym calloc,
            free = sym free,
            out("rax") _,
            out("rcx") _,
            out("rdi") _,
            out("rsi") _,
            out("r8") _,
            lateout("rbx") _,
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
            "1:",                     // loop start
            "mov eax, [{ptr} + rcx*4]", // load u32 element at ptr[i]
            "inc eax",                // increment 32-bit value
            "mov [{ptr} + rcx*4], eax", // store updated u32 back to ptr[i]
            "inc rcx",                // i += 1
            "cmp rcx, {len}",         // compare index with slice length
            "jb 1b",                  // loop while i < len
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