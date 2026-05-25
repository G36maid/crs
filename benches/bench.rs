// benches/bench.rs — benchmark (like Rust's benches/)
// Simple microbenchmark — no external deps.

#include "../src/lib.rs"

#include <chrono>
#include <iostream>

using namespace crs;
using hrclock = std::chrono::high_resolution_clock;

int main() {
    constexpr int N = 1'000'000;

    // Build a large Vec
    Vec<int> data;
    data.reserve(N);
    for (int i = 0; i < N; ++i) {
        data.push_back(i);
    }

    // Benchmark: filter + map + sum
    auto start = hrclock::now();

    auto evens = filter(data, [](int x) { return x % 2 == 0; });
    auto doubled = map(evens, [](int x) { return x * 2; });
    long long total = sum(doubled);

    auto end = hrclock::now();
    auto ms = std::chrono::duration_cast<std::chrono::microseconds>(end - start).count();

    std::cout << "bench: filter + map + sum over " << N << " elements" << std::endl;
    std::cout << "  result = " << total << std::endl;
    std::cout << "  time   = " << ms << " us" << std::endl;

    return 0;
}
