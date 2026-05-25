#include "lib.rs"
using namespace crs;

int main() {
    // let name = String::from("world");
    String name = "world";

    // println!("Hello, {}!", name);
    println("Hello, {}!", name);

    // let numbers = vec![1, 2, 3, 4, 5];
    Vec<int> numbers = {1, 2, 3, 4, 5};

    // let doubled: Vec<i32> = numbers.iter().map(|x| x * 2).collect();
    auto doubled = map(numbers, [](int x) { return x * 2; });

    // let total: i32 = numbers.iter().sum();
    auto total = sum(numbers);

    println("numbers: {} elements", numbers.size());
    println("sum = {}", total);
    println("doubled sum = {}", sum(doubled));

    // ── std::expected (C++23) = Rust's Result<T, E> ──
    Result<int, String> ok = 42;                              // Ok(42)
    Result<int, String> err = std::unexpected(String{"something went wrong"});

    println("ok.value()      = {}", ok.value());
    println("ok.value_or(0)  = {}", ok.value_or(0));
    println("err.value_or(-1)= {}", err.value_or(-1));
    println("err.error()     = {}", err.error());

    // ── Option<T> = std::optional ──
    Option<int> some = 10;
    Option<int> none = std::nullopt;

    println("some.value_or(0)= {}", some.value_or(0));
    println("none.value_or(0)= {}", none.value_or(0));

    // ── std::ranges pipeline (iter().filter().map()) ──
    auto pipeline_result = sum(
        numbers
        | std::views::filter([](int x) { return x % 2 != 0; })
        | std::views::transform([](int x) { return x * x; })
    );
    println("sum of odd squares via pipeline = {}", pipeline_result);

    // ── enumerate ──
    for (auto [i, v] : enumerate(numbers)) {
        println("  [{}] = {}", i, v);
    }

    // ── dbg! ──
    [[maybe_unused]] auto val = dbg(total);

    // ── format! with real {} ──
    auto msg = format("the answer is {}", 42);
    println("{}", msg);

    return 0;
}
