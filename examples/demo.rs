#include "../src/lib.rs"

#include <ranges>
#include <sstream>

using namespace crs;

int main() {
    println("=== crs demo ===");

    Vec<int> nums = {1, 2, 3, 4, 5, 6, 7, 8, 9, 10};

    auto even_strs = map(
        filter(nums, [](int x) { return x % 2 == 0; }),
        [](int x) { return to_string(x); }
    );

    std::ostringstream oss;
    for (bool first = true; auto& s : even_strs) {
        if (!first) oss << ' ';
        oss << s;
        first = false;
    }
    println("evens: {}", oss.str());

    auto total = sum(
        nums
        | std::views::filter([](int x) { return x % 2 == 0; })
        | std::views::transform([](int x) { return x * x; })
    );
    println("sum of even squares = {}", total);

    for (auto [i, v] : enumerate(nums | std::views::take(5))) {
        println("  [{}] = {}", i, v);
    }

    return 0;
}
