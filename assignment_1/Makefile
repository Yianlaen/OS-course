.PHONY: prepare
prepare:
	cp file/src/ans.rs answer/file.rs
	cp kernel_callback/src/ans.rs answer/kernel_callback.rs
	cp guard/src/ans.rs answer/guard.rs

.PHONY: check_file
check_file: prepare
	cd file && ./eval.sh

.PHONY: check_kernel_callback
check_kernel_callback: prepare
	cd kernel_callback && ./eval.sh

.PHONY: check_guard
check_guard: prepare
	cd guard && ./eval.sh

.PHONY: check_all
check_all: prepare check_kernel_callback check_file check_guard
