#include "../src/lib.rs"

#include <cassert>

using namespace crs;

template<typename F>
void run_test(const char* name, F fn) {
    fn();
    println("  {} ... ok", name);
}

int main() {
    int passed = 0;
    constexpr int total = 10;

    println("running {} tests", total);

    run_test("test_greeting", [&] {
        auto result = greeting("crs");
        assert(result == "Hello, crs!");
        passed++;
    });

    run_test("test_map", [&] {
        Vec<int> v = {1, 2, 3};
        auto doubled = map(v, [](int x) { return x * 2; });
        assert(doubled.size() == 3);
        assert((doubled == Vec<int>{2, 4, 6}));
        passed++;
    });

    run_test("test_filter", [&] {
        Vec<int> v = {1, 2, 3, 4, 5, 6};
        auto evens = filter(v, [](int x) { return x % 2 == 0; });
        assert(evens.size() == 3);
        assert((evens == Vec<int>{2, 4, 6}));
        passed++;
    });

    run_test("test_sum", [&] {
        Vec<int> v = {1, 2, 3, 4, 5};
        assert(sum(v) == 15);
        passed++;
    });

    run_test("test_result_ok", [&] {
        Result<int, String> r = 42;
        assert(r.has_value());
        assert(!r.has_value() == false);
        assert(r.value() == 42);
        assert(r.value_or(0) == 42);
        passed++;
    });

    run_test("test_result_err", [&] {
        Result<int, String> r = std::unexpected("fail");
        assert(!r.has_value());
        assert(r.value_or(-1) == -1);
        assert(r.error() == "fail");
        passed++;
    });

    run_test("test_option", [&] {
        Option<int> some = 10;
        Option<int> none = std::nullopt;
        assert(some.has_value());
        assert(!none.has_value());
        assert(some.value_or(0) == 10);
        assert(none.value_or(0) == 0);
        passed++;
    });

    run_test("test_enumerate", [&] {
        Vec<int> v = {10, 20, 30};
        Vec<std::pair<size_t, int>> pairs;
        for (auto [i, val] : enumerate(v)) {
            pairs.emplace_back(i, val);
        }
        assert(pairs.size() == 3);
        assert(pairs[0].second == 10);
        assert(pairs[2].first == 2);
        passed++;
    });

    run_test("test_ranges_pipeline", [&] {
        Vec<int> v = {1, 2, 3, 4, 5, 6};
        auto result = sum(
            v
            | std::views::filter([](int x) { return x % 2 == 0; })
            | std::views::transform([](int x) { return x * x; })
        );
        assert(result == 4 + 16 + 36);
        passed++;
    });

    run_test("test_format_placeholders", [&] {
        auto s = format("{} + {} = {}", 1, 2, 3);
        assert(s == "1 + 2 = 3");
        passed++;
    });

    println("\ntest result: ok. {} passed; 0 failed; 0 measured", passed);
    return passed == total ? 0 : 1;
}
