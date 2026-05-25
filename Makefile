CXX      := g++
CXXFLAGS := -x c++ -std=c++23 -Wall -Wextra -Wpedantic -I include
LDFLAGS  :=

BUILDDIR := target
SRCDIR   := src

MODE     ?= debug

ifeq ($(MODE), release)
CXXFLAGS += -O2 -DNDEBUG
endif

.PHONY: all build run test bench example clean release

all: build

build: $(BUILDDIR)/crs

$(BUILDDIR)/crs: $(SRCDIR)/main.rs $(SRCDIR)/lib.rs | $(BUILDDIR)
	$(CXX) $(CXXFLAGS) -o $@ $< $(LDFLAGS)

run: build
	./$(BUILDDIR)/crs

release: MODE = release
release: clean build
	@echo "release build → $(BUILDDIR)/crs"

test: $(BUILDDIR)/it_test
	./$(BUILDDIR)/it_test

$(BUILDDIR)/it_test: tests/it_test.rs $(SRCDIR)/lib.rs | $(BUILDDIR)
	$(CXX) $(CXXFLAGS) -o $@ $< $(LDFLAGS)

bench: $(BUILDDIR)/bench
	./$(BUILDDIR)/bench

$(BUILDDIR)/bench: benches/bench.rs $(SRCDIR)/lib.rs | $(BUILDDIR)
	$(CXX) $(CXXFLAGS) -O2 -o $@ $< $(LDFLAGS)

example: $(BUILDDIR)/demo
	./$(BUILDDIR)/demo

$(BUILDDIR)/demo: examples/demo.rs $(SRCDIR)/lib.rs | $(BUILDDIR)
	$(CXX) $(CXXFLAGS) -o $@ $< $(LDFLAGS)

clean:
	rm -rf $(BUILDDIR)/*

$(BUILDDIR):
	mkdir -p $(BUILDDIR)
