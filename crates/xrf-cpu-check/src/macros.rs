/// Makes the Windows binary it is written in check the processor before the static initialisers of the C++ libraries it
/// links, which run before `main`. `$program` is the title of the error box, a C string in ASCII.
///
/// The C runtime calls the functions listed in the `.CRT$XC*` sections in the order of the sections' names, and Visual
/// C++ lists static initialisers in `.CRT$XCU`. On other systems it expands to nothing, so `main` still checks with
/// [`CpuCheck::report_to_console`](crate::CpuCheck::report_to_console).
#[macro_export]
macro_rules! check_before_main {
  ($program:expr) => {
    #[cfg(windows)]
    const _: () = {
      extern "C" fn check() {
        $crate::CpuCheck::stop_before_main($program);
      }

      #[expect(
        unsafe_code,
        reason = "only a named section runs a function before the static initialisers"
      )]
      // SAFETY: the section holds pointers to C functions without arguments, as this is.
      #[unsafe(link_section = ".CRT$XCB")]
      #[used]
      static CHECK: extern "C" fn() = check;
    };
  };
}
