LAKE_BUILD := lake build --log-level=warning

current: onigiri

onigiri: generate
	lake build Onigiri

focus: check
	lake build
	# slope build Onigiri

all: check
	slope build

check: generate
	slope check

generate:
	slope generate Onigiri
	slope generate Onigiri.Defs

sorry:
	rg sorry -t lean --colors 'match:fg:yellow' --colors 'line:fg:white'

# First-time Setup =============================================================

setup:
	lake exe cache get

install:
	make -C fmt install

# Running Lean Binaries ========================================================

.PHONY: dino
