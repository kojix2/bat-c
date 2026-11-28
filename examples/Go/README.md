## Go examples

### Build and run (dynamic linking)

```sh
cd examples/Go
make
make run-basic
make run-self_print
```

### Static linking

```sh
cd examples/Go
make static-basic
make static-self_print
./basic-static
./self_print-static
```

Notes: Uses cgo to call `bat_pretty_print_to_string()` and `bat_free_string()`. The Makefile embeds rpath for dynamic builds. The static targets link `libbat_c.a` directly instead of loading the shared bat-c library.
