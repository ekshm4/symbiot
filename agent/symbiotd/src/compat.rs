//! Build-host compatibility shims.
//!
//! These exist so a package built on a new distribution still runs on an older
//! one. They are not features and nothing in the Agent calls them.

/// `__isoc23_strtol` — present only from glibc 2.38.
///
/// Why this is here: SQLCipher's amalgamation does
///
/// ```c
/// #if defined(__GNUC__) && !defined(_GNU_SOURCE)
/// # define _GNU_SOURCE
/// #endif
/// ```
///
/// and glibc's `features.h` turns `_GNU_SOURCE` into `_ISOC2X_SOURCE`, which
/// makes `stdlib.h` redirect every `strtol` call to `__isoc23_strtol`. The C
/// file defines `_GNU_SOURCE` itself, so **no compiler flag can prevent it** —
/// `-std=gnu17` reaches the compile and changes nothing, which is what made
/// this look unfixable for a while.
///
/// The effect was that one symbol raised the whole package's floor to glibc
/// 2.38, so the `.deb` refused to install on Debian 12 (2.36) or Ubuntu 22.04
/// (2.35) and the acceptance test's main clause could not run anywhere.
///
/// Defining it here resolves the reference locally and drops the 2.38
/// dependency. The only difference between the two functions is that the C23
/// variant also accepts a `0b`/`0B` binary prefix when `base` is 0 or 2;
/// forwarding to `strtol` gives the C17 behaviour, which is the behaviour the
/// amalgamation was written against and the behaviour it got on every glibc
/// before 2.38. SQLite parses decimal and hexadecimal here, so no call site
/// can tell the difference.
///
/// This is a shim, not a fix for the root cause. Building against the oldest
/// supported glibc removes the need for it; see `BUILD-STATUS.md`.
#[no_mangle]
pub unsafe extern "C" fn __isoc23_strtol(
    nptr: *const core::ffi::c_char,
    endptr: *mut *mut core::ffi::c_char,
    base: core::ffi::c_int,
) -> core::ffi::c_long {
    extern "C" {
        // The unversioned symbol, available since glibc 2.2.5.
        fn strtol(
            nptr: *const core::ffi::c_char,
            endptr: *mut *mut core::ffi::c_char,
            base: core::ffi::c_int,
        ) -> core::ffi::c_long;
    }
    strtol(nptr, endptr, base)
}
