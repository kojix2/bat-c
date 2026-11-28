use bat::{Input, PrettyPrinter};
use std::ffi::{CStr, CString};
use std::os::raw::c_char;
use std::slice;

/// Input type for FFI entry points.
#[repr(C)]
pub enum BatInputType {
    /// A UTF-8 byte array. Length is the number of bytes.
    BatBytes,
    /// A null-terminated UTF-8 file path. Length is ignored.
    BatFile,
    /// An array of non-NULL, null-terminated UTF-8 file paths. Length is the number of paths.
    BatFiles,
}

impl TryFrom<i32> for BatInputType {
    type Error = String;

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(BatInputType::BatBytes),
            1 => Ok(BatInputType::BatFile),
            2 => Ok(BatInputType::BatFiles),
            _ => Err(format!(
                "invalid input_type: {} (expected 0=BatBytes, 1=BatFile, 2=BatFiles)",
                value
            )),
        }
    }
}

/// Options passed by value to the print functions.
#[repr(C)]
pub struct BatPrintOptions {
    /// Number of spaces per tab.
    tab_width: usize,
    /// Enable colored output.
    colored_output: bool,
    /// Use 24-bit colors.
    true_color: bool,
    /// Show file headers.
    header: bool,
    /// Show line numbers.
    line_numbers: bool,
    /// Show grid borders.
    grid: bool,
    /// Show horizontal rules between files.
    rule: bool,
    /// Show non-printable characters.
    show_nonprintable: bool,
    /// Mark omitted lines.
    snip: bool,
    /// Text wrapping mode (0 = none, 1 = character).
    wrapping_mode: usize,
    /// Use italic text.
    use_italics: bool,
    /// Paging mode (0 = never, 1 = always, 2 = quit if one screen).
    paging_mode: usize,
    /// Line number to highlight (0 = no highlight).
    highlight_line: usize,
}

impl BatPrintOptions {
    fn apply_to_printer(&self, printer: &mut PrettyPrinter) {
        printer
            .tab_width(Some(self.tab_width))
            .colored_output(self.colored_output)
            .true_color(self.true_color)
            .header(self.header)
            .line_numbers(self.line_numbers)
            .grid(self.grid)
            .rule(self.rule)
            .show_nonprintable(self.show_nonprintable)
            .snip(self.snip)
            .wrapping_mode(convert_wrapping_mode(self.wrapping_mode))
            .use_italics(self.use_italics)
            .paging_mode(convert_paging_mode(self.paging_mode))
            .highlight(self.highlight_line);
    }
}

unsafe fn to_str<'a>(cstr: *const c_char) -> Result<&'a str, String> {
    unsafe { CStr::from_ptr(cstr) }
        .to_str()
        .map_err(|err| err.to_string())
}

fn convert_wrapping_mode(mode: usize) -> bat::WrappingMode {
    match mode {
        1 => bat::WrappingMode::Character,
        _ => bat::WrappingMode::NoWrapping(false),
    }
}

fn convert_paging_mode(mode: usize) -> bat::PagingMode {
    match mode {
        1 => bat::PagingMode::Always,
        2 => bat::PagingMode::QuitIfOneScreen,
        _ => bat::PagingMode::Never,
    }
}

unsafe fn set_input(
    printer: &mut PrettyPrinter,
    input_type: BatInputType,
    input: *const c_char,
    length: usize,
) -> Result<(), String> {
    match input_type {
        BatInputType::BatBytes => {
            let bytes = if length == 0 {
                &[]
            } else {
                if input.is_null() {
                    return Err("BatBytes input pointer is NULL while length > 0".into());
                }
                unsafe { slice::from_raw_parts(input.cast::<u8>(), length) }
            };
            std::str::from_utf8(bytes).map_err(|err| err.to_string())?;
            printer.input(Input::from_bytes(bytes));
        }
        BatInputType::BatFile => {
            if input.is_null() {
                return Err("BatFile input pointer is NULL".into());
            }
            let file_path = unsafe { to_str(input)? };
            printer.input_file(file_path);
        }
        BatInputType::BatFiles => {
            if length == 0 {
                return Ok(());
            }
            if input.is_null() {
                return Err("BatFiles input pointer is NULL while length > 0".into());
            }

            let raw_paths = unsafe { slice::from_raw_parts(input.cast::<*const c_char>(), length) };
            for (i, &ptr) in raw_paths.iter().enumerate() {
                if ptr.is_null() {
                    return Err(format!("BatFiles path at index {} is NULL", i));
                }
                let path = unsafe { to_str(ptr) }.map_err(|err| {
                    format!("BatFiles path at index {} is not valid UTF-8: {}", i, err)
                })?;
                printer.input(Input::from_file(path));
            }
        }
    }
    Ok(())
}

unsafe fn prepare_printer<'a>(
    input: *const c_char,
    length: usize,
    input_type: i32,
    language: *const c_char,
    theme: *const c_char,
    options: BatPrintOptions,
) -> Result<PrettyPrinter<'a>, String> {
    let input_type = BatInputType::try_from(input_type)?;
    let mut printer = PrettyPrinter::new();

    if !language.is_null() {
        printer.language(unsafe { to_str(language)? });
    }

    if !theme.is_null() {
        printer.theme(unsafe { to_str(theme)? });
    }

    options.apply_to_printer(&mut printer);

    unsafe { set_input(&mut printer, input_type, input, length)? };

    Ok(printer)
}

fn report_error(error: impl std::fmt::Display) -> i32 {
    eprintln!("{error}");
    1
}

/// Prints highlighted output. Returns 0 on success or 1 on error.
///
/// `input_type` must be one of the values in `BatInputType`.
/// `language` and `theme` may be NULL to use auto-detection and the default theme, respectively.
///
/// # Safety
/// `input` and `length` must follow the contract for `input_type`. For `BatBytes`
/// and `BatFiles`, `input` may be NULL if `length` is zero. If non-NULL,
/// `language` and `theme` must point to null-terminated UTF-8 strings.
#[no_mangle]
pub unsafe extern "C" fn bat_pretty_print(
    input: *const c_char,
    length: usize,
    input_type: i32,
    language: *const c_char,
    theme: *const c_char,
    options: BatPrintOptions,
) -> i32 {
    let mut printer =
        match unsafe { prepare_printer(input, length, input_type, language, theme, options) } {
            Ok(printer) => printer,
            Err(err) => return report_error(err),
        };

    match printer.print() {
        Ok(true) => 0,
        Ok(false) => 1, // bat has already reported the input error.
        Err(err) => report_error(err),
    }
}

/// Prints highlighted output into an allocated C string. Returns 0 on success or 1 on error.
///
/// On success, `*output_length` is the number of bytes, excluding the final NUL.
/// On error, neither output parameter is modified.
///
/// # Safety
/// Input pointers follow the same contract as `bat_pretty_print`.
/// `output` and `output_length` must be non-NULL pointers to writable storage.
/// After a successful call, free `*output` exactly once with `bat_free_string`, not `free`.
#[no_mangle]
pub unsafe extern "C" fn bat_pretty_print_to_string(
    input: *const c_char,
    length: usize,
    input_type: i32,
    language: *const c_char,
    theme: *const c_char,
    options: BatPrintOptions,
    output: *mut *const c_char,
    output_length: *mut usize,
) -> i32 {
    if output.is_null() || output_length.is_null() {
        return report_error("output and output_length must be non-NULL");
    }

    let mut printer =
        match unsafe { prepare_printer(input, length, input_type, language, theme, options) } {
            Ok(printer) => printer,
            Err(err) => return report_error(err),
        };

    let mut output_str = String::new();
    match printer.print_with_writer(Some(&mut output_str)) {
        Ok(true) => {}
        Ok(false) => return report_error("Error printing."),
        Err(err) => return report_error(err),
    }

    let output_cstr = match CString::new(output_str) {
        Ok(output_cstr) => output_cstr,
        Err(err) => return report_error(err),
    };
    unsafe {
        *output_length = output_cstr.as_bytes().len();
        *output = output_cstr.into_raw();
    }
    0
}

/// Frees a string returned by `bat_pretty_print_to_string`.
///
/// # Safety
/// `s` must be NULL or a live pointer returned by `bat_pretty_print_to_string`.
/// Passing NULL does nothing.
#[no_mangle]
pub unsafe extern "C" fn bat_free_string(s: *const c_char) {
    if !s.is_null() {
        drop(unsafe { CString::from_raw(s.cast_mut()) });
    }
}

/// Returns the version of the library as a static string. Do not free it.
#[no_mangle]
pub extern "C" fn bat_c_version() -> *const c_char {
    static VERSION: &str = concat!(env!("CARGO_PKG_VERSION"), "\0");
    VERSION.as_ptr().cast()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CString;

    fn test_options() -> BatPrintOptions {
        BatPrintOptions {
            tab_width: 4,
            colored_output: true,
            true_color: true,
            header: true,
            line_numbers: true,
            grid: true,
            rule: true,
            show_nonprintable: false,
            snip: true,
            wrapping_mode: 1,
            use_italics: true,
            paging_mode: 0,
            highlight_line: 0,
        }
    }

    #[test]
    fn test_bat_pretty_print_bytes() {
        let input = "<span style=\"color: #ff00cc\">Hello world!</span>\n";
        let input_cstr = CString::new(input).unwrap();
        let language_cstr = CString::new("html").unwrap();
        let options = test_options();

        let result = unsafe {
            bat_pretty_print(
                input_cstr.as_ptr(),
                input.len(),
                BatInputType::BatBytes as i32,
                language_cstr.as_ptr(),
                std::ptr::null(),
                options,
            )
        };

        assert_eq!(result, 0);
    }

    #[test]
    fn test_bat_pretty_print_file() {
        let file_path = "test/test_input.html";
        let file_path_cstr = CString::new(file_path).unwrap();
        let language_cstr = CString::new("html").unwrap();
        let options = test_options();

        let result = unsafe {
            bat_pretty_print(
                file_path_cstr.as_ptr(),
                0,
                BatInputType::BatFile as i32,
                language_cstr.as_ptr(),
                std::ptr::null(),
                options,
            )
        };

        assert_eq!(result, 0);
    }

    #[test]
    fn test_bat_pretty_print_files() {
        let file_paths = ["test/test_input1.html", "test/test_input2.html"];
        let file_paths_cstr: Vec<CString> = file_paths
            .iter()
            .map(|&s| CString::new(s).unwrap())
            .collect();
        let file_paths_ptr: Vec<*const c_char> =
            file_paths_cstr.iter().map(|s| s.as_ptr()).collect();
        let language_cstr = CString::new("html").unwrap();
        let options = test_options();

        let result = unsafe {
            bat_pretty_print(
                file_paths_ptr.as_ptr() as *const c_char,
                file_paths.len(),
                BatInputType::BatFiles as i32,
                language_cstr.as_ptr(),
                std::ptr::null(),
                options,
            )
        };

        assert_eq!(result, 0);
    }

    #[test]
    fn test_bat_pretty_print_to_string() {
        let input = "<span style=\"color: #ff00cc\">Hello world!</span>\n";
        let input_cstr = CString::new(input).unwrap();
        let language_cstr = CString::new("html").unwrap();
        let options = test_options();

        let mut output_str = std::ptr::null();
        let mut output_length = 0;
        let result = unsafe {
            bat_pretty_print_to_string(
                input_cstr.as_ptr(),
                input.len(),
                BatInputType::BatBytes as i32,
                language_cstr.as_ptr(),
                std::ptr::null(),
                options,
                &mut output_str,
                &mut output_length,
            )
        };

        assert_eq!(result, 0);
        assert!(!output_str.is_null());

        let output = unsafe { CStr::from_ptr(output_str).to_str().unwrap() };
        assert!(output.contains("Hello world!"));

        unsafe {
            bat_free_string(output_str);
        }
    }

    #[test]
    fn test_highlight_line_does_not_emit_ansi_when_colors_are_disabled() {
        let input = c"highlighted line\n";
        let options = BatPrintOptions {
            colored_output: false,
            header: false,
            line_numbers: false,
            grid: false,
            rule: false,
            highlight_line: 1,
            ..test_options()
        };
        let mut output = std::ptr::null();
        let mut output_length = 0;

        let result = unsafe {
            bat_pretty_print_to_string(
                input.as_ptr(),
                input.to_bytes().len(),
                BatInputType::BatBytes as i32,
                std::ptr::null(),
                c"ansi".as_ptr(),
                options,
                &mut output,
                &mut output_length,
            )
        };

        assert_eq!(result, 0);
        assert!(!output.is_null());
        assert_eq!(unsafe { CStr::from_ptr(output) }, input);
        assert_eq!(output_length, input.to_bytes().len());
        unsafe { bat_free_string(output) };
    }

    #[test]
    fn test_bat_c_version() {
        let version = unsafe { CStr::from_ptr(bat_c_version()).to_str().unwrap() };
        assert_eq!(version, env!("CARGO_PKG_VERSION"));
    }

    #[test]
    fn test_bat_pretty_print_invalid_input_type() {
        let input = CString::new("hello\n").unwrap();
        let result = unsafe {
            bat_pretty_print(
                input.as_ptr(),
                6,
                999,
                std::ptr::null(),
                std::ptr::null(),
                test_options(),
            )
        };

        assert_eq!(result, 1);
    }

    #[test]
    fn test_missing_file_returns_error_from_both_entry_points() {
        let path = c"test/does-not-exist.html";
        let mut output = c"unchanged".as_ptr();
        let mut output_length = 9;
        unsafe {
            assert_eq!(
                bat_pretty_print(
                    path.as_ptr(),
                    0,
                    BatInputType::BatFile as i32,
                    std::ptr::null(),
                    std::ptr::null(),
                    test_options(),
                ),
                1
            );
            assert_eq!(
                bat_pretty_print_to_string(
                    path.as_ptr(),
                    0,
                    BatInputType::BatFile as i32,
                    std::ptr::null(),
                    std::ptr::null(),
                    test_options(),
                    &mut output,
                    &mut output_length,
                ),
                1
            );
        }
        assert_eq!(unsafe { CStr::from_ptr(output) }, c"unchanged");
        assert_eq!(output_length, 9);
    }

    #[test]
    fn test_empty_file_list_accepts_null_pointer() {
        let mut output = std::ptr::null();
        let mut output_length = usize::MAX;
        let result = unsafe {
            bat_pretty_print_to_string(
                std::ptr::null(),
                0,
                BatInputType::BatFiles as i32,
                std::ptr::null(),
                std::ptr::null(),
                test_options(),
                &mut output,
                &mut output_length,
            )
        };

        assert_eq!(result, 0);
        assert!(!output.is_null());
        assert_eq!(unsafe { CStr::from_ptr(output) }, c"");
        assert_eq!(output_length, 0);
        unsafe { bat_free_string(output) };
    }

    #[test]
    fn test_bat_pretty_print_to_string_null_output_ptrs() {
        let input = CString::new("hello\n").unwrap();
        let mut output_length = 0usize;
        let result = unsafe {
            bat_pretty_print_to_string(
                input.as_ptr(),
                6,
                BatInputType::BatBytes as i32,
                std::ptr::null(),
                std::ptr::null(),
                test_options(),
                std::ptr::null_mut(),
                &mut output_length,
            )
        };

        assert_eq!(result, 1);
    }
}
