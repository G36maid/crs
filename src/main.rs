#include "lib.rs"
using namespace crs;

int main() {

    String name = String("world");

    println("Hello, " + name + "!");

    Vec<int> numbers = {1, 2, 3, 4, 5};

    auto doubled = map(numbers, [](int x) { return x * 2; });

    int total = sum(numbers);

    println("numbers: " + to_string(numbers.size()) + " elements");
    println("sum = " + to_string(total));
    println("doubled sum = " + to_string(sum(doubled)));

    // Result<i32, String> — Rust-style error handling
    auto ok = Result<int, String>::Ok(42);
    auto err = Result<int, String>::Err(String("something went wrong"));

    println("ok.unwrap() = " + to_string(ok.unwrap()));
    println("ok.unwrap_or(0) = " + to_string(ok.unwrap_or(0)));
    println("err.unwrap_or(-1) = " + to_string(err.unwrap_or(-1)));

    // Option<i32>
    Option<int> some = 10;
    Option<int> none = std::nullopt;

    println("some.value_or(0) = " + to_string(some.value_or(0)));
    println("none.value_or(0) = " + to_string(none.value_or(0)));

    return 0;
}
