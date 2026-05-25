CXX      := g++
CXXFLAGS := -x c++ -std=c++17 -Wall -Wextra -I include
LDFLAGS  :=

BUILDDIR := target
SRCDIR   := src

# ── crs build (like cargo build) ──────────────────────────
.PHONY: all build run test bench example clean

all: build

build: $(BUILDDIR)/crs

$(BUILDDIR)/crs: $(SRCDIR)/main.rs $(SRCDIR)/lib.rs | $(BUILDDIR)
	$(CXX) $(CXXFLAGS) -o $@ $< $(LDFLAGS)

run: build
	./$(BUILDDIR)/crs

# ── crs test (like cargo test) ────────────────────────────
test: $(BUILDDIR)/it_test
	./$(BUILDDIR)/it_test

$(BUILDDIR)/it_test: tests/it_test.rs $(SRCDIR)/lib.rs | $(BUILDDIR)
	$(CXX) $(CXXFLAGS) -o $@ $< $(LDFLAGS)

# ── crs bench (like cargo bench) ──────────────────────────
bench: $(BUILDDIR)/bench
	./$(BUILDDIR)/bench

$(BUILDDIR)/bench: benches/bench.rs $(SRCDIR)/lib.rs | $(BUILDDIR)
	$(CXX) $(CXXFLAGS) -O2 -o $@ $< $(LDFLAGS)

# ── crs run --example demo ────────────────────────────────
example: $(BUILDDIR)/demo
	./$(BUILDDIR)/demo

$(BUILDDIR)/demo: examples/demo.rs $(SRCDIR)/lib.rs | $(BUILDDIR)
	$(CXX) $(CXXFLAGS) -o $@ $< $(LDFLAGS)

# ── crs clean (like cargo clean) ──────────────────────────
clean:
	rm -rf $(BUILDDIR)/*

$(BUILDDIR):
	mkdir -p $(BUILDDIR)
