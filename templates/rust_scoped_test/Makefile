APP_NAME := rust_scoped_test
RAW_SURFACE := 1
SRCS     := 

RUST_LIB := rust/target/thumbv7a-none-eabi/release/libhb_rusttest.a
LDLIBS_LVGL := $(RUST_LIB)
include ../../sdk/hb_app.mk

$(RUST_LIB): FORCE
	cd rust && RUSTC_BOOTSTRAP=1 cargo build --release

FORCE:
