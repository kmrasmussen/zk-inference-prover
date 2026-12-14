//! Stand-ins for the CUDA library's symbols in a build without the `cuda`
//! feature.
//!
//! Some code that calls into the library is compiled on every build and only
//! takes its CUDA path at run time, so the linker still needs the symbols. Each
//! stand-in aborts with the symbol's name: reaching one means a CUDA path was
//! taken in a build that has no CUDA, which is a bug in the caller, not a result.

/// Defines each named symbol as an `extern "C"` function that aborts.
///
/// The stand-ins take no arguments and never return. They are only ever reached
/// through the `extern` declarations elsewhere, whose signatures differ; that is
/// sound in practice because the stand-in reads no argument and does not return.
#[macro_export]
macro_rules! cuda_abort_stubs {
    ($($name:ident),* $(,)?) => {
        $(
            #[unsafe(no_mangle)]
            pub extern "C" fn $name() -> ! {
                eprintln!(concat!(
                    "CUDA function `", stringify!($name),
                    "` called in a build without the `cuda` feature"
                ));
                std::process::abort()
            }
        )*
    };
}

cuda_abort_stubs!(
    cuda_free_memory,
    cuda_alloc_zeroes_uint32_t,
    cuda_malloc_uint32_t,
    copy_uint32_t_vec_from_device_to_host,
    copy_uint32_t_vec_from_host_to_device,
);
