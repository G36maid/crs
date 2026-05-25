// examples/demo.rs — example binary (like Rust's examples/)

#include "../src/lib.rs"

#include <iostream>

using namespace crs;

int main() {
    std::cout << "=== crs demo ===" << std::endl;

    // Chain: filter even, map to string, collect
    Vec<int> nums = {1, 2, 3, 4, 5, 6, 7, 8, 9, 10};

    auto evens = filter(nums, [](int x) { return x % 2 == 0; });
    auto even_strs = map(evens, [](int x) { return to_string(x); });

    std::cout << "evens: ";
    for (const auto& s : even_strs) {
        std::cout << s << " ";
    }
    std::cout << std::endl;

    // Sum of squares of evens
    auto squares = map(evens, [](int x) { return x * x; });
    auto total = sum(squares);

    println("sum of even squares = " + to_string(total));

    return 0;
}
