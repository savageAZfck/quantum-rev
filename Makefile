SHELL := /bin/bash
ROOT := $(CURDIR)
COYOTE ?= $(HOME)/coyote-apple/target/release/coyote-apple
FFMPEG ?= $(shell command -v ffmpeg 2>/dev/null)
ifeq ($(strip $(FFMPEG)),)
FFMPEG := $(firstword $(wildcard $(HOME)/Library/*/*/lib/*/site-packages/imageio_ffmpeg/binaries/ffmpeg-*))
endif

.PHONY: all build gen fonts demo demo_1080 demo_hq prove prove_qec_decoder prove_burst_rewind \
        prove_qec_revtrain prove_blind_qverify prove_lattice_mesh prove_ane_latency prove_verilog \
        prove_demo prove_demo_hq audit_bundle verify_audit update_receipts clean

all: prove

build:
	mkdir -p build artifacts/ane artifacts/verilog artifacts/logs artifacts/certs
	rustc -O tools/gen_quantum.rs -o build/gen_quantum
	rustc -O tools/quantum_witness.rs -o build/quantum_witness
	rustc -O --edition 2021 demo/render_hq.rs -o build/render_hq
	cd tools/ane_quantum && cargo build --release --offline
	cd tools/verilog_export && cargo build --release --offline
	chmod +x tests/*.sh

gen: build
	./build/gen_quantum "$(ROOT)" > /dev/null

fonts:
	@if [ ! -f demo/fonts/display.bin ] || [ ! -f demo/fonts/medium.bin ] || [ ! -f demo/fonts/mono.bin ]; then \
		swift demo/gen_font_atlas.swift demo/fonts; \
	fi

demo: build fonts
	mkdir -p demo
	FFMPEG="$(FFMPEG)" ./build/render_hq demo/quantum_rev_showcase_4k60.mp4
	@if [ -n "$(FFMPEG)" ]; then FFMPEG="$(FFMPEG)" bash tests/prove_demo_hq.sh; else echo "ffmpeg not found; set FFMPEG"; exit 1; fi

demo_1080: build
	mkdir -p demo
	@if [ ! -s demo/quantum_rev_showcase_4k60.mp4 ]; then \
		FFMPEG="$(FFMPEG)" ./build/render_hq demo/quantum_rev_showcase_4k60.mp4; \
	fi
	@if [ -n "$(FFMPEG)" ]; then \
		"$(FFMPEG)" -y -loglevel error -i demo/quantum_rev_showcase_4k60.mp4 -vf scale=1920:1080 -r 30 \
			-c:v libx264 -preset medium -crf 18 -profile:v high -pix_fmt yuv420p \
			-c:a aac -b:a 192k -ar 48000 -ac 2 -shortest -movflags +faststart demo/quantum_rev_showcase.mp4; \
	else echo "ffmpeg not found; set FFMPEG"; exit 1; fi
	@if [ -n "$(FFMPEG)" ]; then FFMPEG="$(FFMPEG)" bash tests/prove_demo.sh; else echo "ffmpeg not found; set FFMPEG"; exit 1; fi

demo_hq: demo

prove_qec_decoder: build
	COYOTE="$(COYOTE)" bash tests/prove_qec_decoder.sh

prove_burst_rewind: build
	COYOTE="$(COYOTE)" bash tests/prove_burst_rewind.sh

prove_qec_revtrain: build
	COYOTE="$(COYOTE)" bash tests/prove_qec_revtrain.sh

prove_blind_qverify: build
	COYOTE="$(COYOTE)" bash tests/prove_blind_qverify.sh

prove_lattice_mesh: build
	COYOTE="$(COYOTE)" bash tests/prove_lattice_mesh.sh

prove_ane_latency: build
	COYOTE="$(COYOTE)" bash tests/prove_ane_latency.sh

prove_verilog: build
	COYOTE="$(COYOTE)" bash tests/prove_verilog.sh

prove_demo: build
	COYOTE="$(COYOTE)" bash tests/prove_demo.sh

prove_demo_hq: build
	COYOTE="$(COYOTE)" bash tests/prove_demo_hq.sh

update_receipts: build
	bash tests/update_readme_receipts.sh

audit_bundle: build
	bash tests/audit_bundle.sh

verify_audit: build
	bash tests/verify_audit.sh

prove: prove_qec_decoder prove_burst_rewind prove_qec_revtrain prove_blind_qverify prove_lattice_mesh \
       prove_ane_latency prove_verilog demo demo_1080
	bash tests/update_readme_receipts.sh
	bash tests/audit_bundle.sh
	bash tests/verify_audit.sh
	@echo "ALL QUANTUM-REV HARNESSES PASS"

clean:
	rm -rf build artifacts
