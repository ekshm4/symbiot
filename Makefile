# Symbiot release entry point — `99-integration/packaging` behaviour 6.
#
# One command per artifact, and `make release VERSION=x.y.z` for all of them.
# A release that needs a remembered sequence of commands is a release that
# will one day be built differently.
#
# What this does NOT do is hidden from nobody: `make release` prints what it
# cannot produce on this machine and why, rather than succeeding with a
# partial set.

VERSION ?= $(shell sed -n 's/^version = "\(.*\)"/\1/p' agent/symbiotd/Cargo.toml | head -1)
ARCH    ?= $(shell uname -m)
OUT     ?= dist

.PHONY: help release agent app check gates clean versions

help:
	@echo "Symbiot $(VERSION) on $(ARCH)"
	@echo
	@echo "  make check      run every test suite"
	@echo "  make gates      run the release gates (tools/dev/check_*.py)"
	@echo "  make agent      build the Agent .deb"
	@echo "  make app        build the App bundles (deb, rpm, appimage)"
	@echo "  make release    everything, into $(OUT)/"
	@echo "  make versions   show every component's version"

versions:
	@python3 tools/dev/check_packaging.py

# Behaviour 4: the versions have to agree before anything is built, because
# the version is what the protocol check compares at connect. Building a
# mismatched set and finding out later wastes the whole release.
release: versions gates check agent app
	@echo
	@echo "Artifacts in $(OUT)/:"
	@ls -1 $(OUT)/ 2>/dev/null || echo "  (none)"
	@echo
	@echo "NOT produced on this machine, and why:"
	@echo "  flatpak        — needs flatpak-builder and a runtime; no builder here"
	@echo "  aarch64/*      — no cross toolchain or emulator on this machine"
	@echo "  signatures     — needs the release signing key (behaviour 5)"
	@echo "See packaging/KNOWN-LIMITATIONS.md."

check:
	cd agent/symbiotd && CARGO_BUILD_JOBS=2 cargo test --offline
	cd app/agent-client && cargo test --offline
	cd app/src-tauri && eval "$$(../../tools/dev/tauri-sdk.sh)" && CARGO_BUILD_JOBS=2 cargo test --offline
	cd app && npx vitest run
	cd app && npx tsc --noEmit

# Every gate is a release blocker, so they run before the artifacts rather
# than after.
gates:
	python3 tools/dev/check_release.py
	python3 tools/dev/check_tools.py
	python3 tools/dev/licenses.py

agent:
	mkdir -p $(OUT)
	bash packaging/build-deb.sh
	@cp -v packaging/*.deb $(OUT)/ 2>/dev/null || true

app:
	mkdir -p $(OUT)
	cd app && npm run build
	cd app/src-tauri && eval "$$(../../tools/dev/tauri-sdk.sh)" && cargo tauri build
	@find app/src-tauri/target -name '*.deb' -o -name '*.rpm' -o -name '*.AppImage' \
	  | xargs -r cp -v -t $(OUT)/ 2>/dev/null || true

clean:
	rm -rf $(OUT)
