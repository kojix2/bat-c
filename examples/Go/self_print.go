package main

/*
#cgo CFLAGS: -I../..
#cgo !bat_c_static LDFLAGS: -L../../target/release -lbat_c
#cgo bat_c_static LDFLAGS: ${SRCDIR}/../../target/release/libbat_c.a
#include "bat.h"
#include <stdlib.h>
*/
import "C"
import (
	"fmt"
	"os"
	"unsafe"
)

func main() {
	filePath := "self_print.go"

	opt := C.BatPrintOptions{
		tab_width:         4,
		colored_output:    C._Bool(true),
		true_color:        C._Bool(true),
		header:            C._Bool(false),
		line_numbers:      C._Bool(true),
		grid:              C._Bool(false),
		rule:              C._Bool(false),
		show_nonprintable: C._Bool(false),
		snip:              C._Bool(true),
		wrapping_mode:     1,
		use_italics:       C._Bool(true),
		paging_mode:       0,
		highlight_line:    0,
	}

	var out *C.char
	var outLen C.size_t

	input := C.CString(filePath)
	language := C.CString("go")
	theme := C.CString("Nord")
	ret := C.bat_pretty_print_to_string(input, 0, C.BatFile, language, theme, opt, &out, &outLen)
	C.free(unsafe.Pointer(input))
	C.free(unsafe.Pointer(language))
	C.free(unsafe.Pointer(theme))

	if ret != 0 {
		fmt.Fprintln(os.Stderr, "error")
		os.Exit(1)
	}

	result := C.GoBytes(unsafe.Pointer(out), C.int(outLen))
	os.Stdout.Write(result)
	C.bat_free_string(out)
}
