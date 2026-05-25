#include "../src/lib.rs"

#include <chrono>

using namespace crs;
using hrclock = std::chrono::high_resolution_clock;

int main() {
    constexpr int N = 1'000'000;

    Vec<int> data(N);
    std::iota(data.begin(), data.end(), 0);

    auto start = hrclock::now();

    auto total = sum(
        data
        | std::views::filter([](int x) { return x % 2 == 0; })
        | std::views::transform([](int x) { return x * 2; })
    );

    auto elapsed = std::chrono::duration_cast<std::chrono::microseconds>(
        hrclock::now() - start
    );

    println("bench: ranges pipeline over {} elements", N);
    println("  result = {}", total);
    println("  time   = {} us", elapsed.count());

    return 0;
}
